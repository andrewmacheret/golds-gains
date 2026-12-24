//! The real network: iroh's public discovery finds the host from the room code, its relays
//! get through any router, and connections upgrade to direct UDP where the routers allow it.

use std::collections::HashMap;
use std::sync::mpsc as std_mpsc;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use iroh::endpoint::{Connection, QuicTransportConfig, VarInt, presets};
use iroh::{Endpoint, SecretKey};
use tokio::sync::mpsc;

use crate::code::Code;
use crate::link::{HOST, Lane, Link, LinkEvent, Peer};

const ALPN: &[u8] = b"golds-gains/online/1";
/// Give up on a silent connection after this long.
const IDLE: Duration = Duration::from_secs(8);
/// Keep looking for the host this long: a brand new code takes a few seconds to be findable.
const FIND_FOR: Duration = Duration::from_secs(25);
/// Reliable messages are length-prefixed; nothing we send comes near this.
const MAX_MESSAGE: usize = 8 << 20;

enum Cmd {
    Send(Peer, Lane, Vec<u8>),
    Drop(Peer),
}

type Conns = Arc<Mutex<HashMap<Peer, Connection>>>;

pub struct IrohLink {
    cmds: mpsc::UnboundedSender<Cmd>,
    events: Mutex<std_mpsc::Receiver<LinkEvent>>,
    conns: Conns,
}

impl IrohLink {
    /// Listen for guests who know `code`.
    pub fn host(code: &Code) -> IrohLink {
        IrohLink::start(code.clone(), true, false)
    }

    /// Find and connect to `code`'s host.
    pub fn join(code: &Code) -> IrohLink {
        IrohLink::start(code.clone(), false, false)
    }

    /// Like `host`/`join` but never using direct UDP, to test the relays from one machine.
    pub fn relay_only(code: &Code, host: bool) -> IrohLink {
        IrohLink::start(code.clone(), host, true)
    }

    fn start(code: Code, host: bool, relay_only: bool) -> IrohLink {
        let (cmds, cmd_rx) = mpsc::unbounded_channel();
        let (events_tx, events) = std_mpsc::channel();
        let conns = Conns::default();
        let shared = conns.clone();
        std::thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build();
            let res = match rt {
                Ok(rt) => {
                    let res = rt.block_on(run(code, host, relay_only, cmd_rx, events_tx.clone(), shared));
                    rt.shutdown_timeout(Duration::from_millis(500));
                    res
                }
                Err(e) => Err(e.to_string()),
            };
            if let Err(e) = res {
                let _ = events_tx.send(LinkEvent::Failed(e));
            }
        });
        IrohLink { cmds, events: Mutex::new(events), conns }
    }
}

impl Link for IrohLink {
    fn send(&mut self, to: Peer, lane: Lane, bytes: Vec<u8>) {
        let _ = self.cmds.send(Cmd::Send(to, lane, bytes));
    }

    fn poll(&mut self) -> Vec<LinkEvent> {
        self.events.lock().map(|rx| rx.try_iter().collect()).unwrap_or_default()
    }

    fn drop_peer(&mut self, peer: Peer) {
        let _ = self.cmds.send(Cmd::Drop(peer));
    }

    fn path(&self, peer: Peer) -> Option<(u32, bool)> {
        let conns = self.conns.lock().ok()?;
        let paths = conns.get(&peer)?.paths();
        let best = paths.iter().find(|p| p.is_selected()).or_else(|| paths.iter().next())?;
        Some((best.rtt().as_millis() as u32, best.is_ip()))
    }
}

async fn run(
    code: Code,
    host: bool,
    relay_only: bool,
    mut cmds: mpsc::UnboundedReceiver<Cmd>,
    events: std_mpsc::Sender<LinkEvent>,
    conns: Conns,
) -> Result<(), String> {
    let idle = IDLE.try_into().map_err(|_| "bad idle timeout".to_string())?;
    let transport =
        QuicTransportConfig::builder().max_idle_timeout(Some(idle)).keep_alive_interval(Duration::from_secs(1)).build();
    let host_key = SecretKey::from_bytes(&code.seed());
    let host_id = host_key.public();
    let mut builder = Endpoint::builder(presets::N0).transport_config(transport);
    if host {
        builder = builder.secret_key(host_key).alpns(vec![ALPN.to_vec()]);
    }
    if relay_only {
        builder = builder.clear_ip_transports();
    }
    let ep = builder.bind().await.map_err(|e| format!("can't open the network: {e}"))?;

    let (new_tx, mut new_rx) = mpsc::unbounded_channel::<Result<Connection, String>>();
    let ep2 = ep.clone();
    let ev = events.clone();
    let finder = tokio::spawn(async move {
        if host {
            if tokio::time::timeout(FIND_FOR, ep2.online()).await.is_err() {
                let _ = new_tx.send(Err("can't reach the internet".into()));
                return;
            }
            let _ = ev.send(LinkEvent::Online);
            while let Some(incoming) = ep2.accept().await {
                let new_tx = new_tx.clone();
                tokio::spawn(async move {
                    if let Ok(accepting) = incoming.accept()
                        && let Ok(conn) = accepting.await
                    {
                        let _ = new_tx.send(Ok(conn));
                    }
                });
            }
        } else {
            let give_up = Instant::now() + FIND_FOR;
            loop {
                match tokio::time::timeout(Duration::from_secs(10), ep2.connect(host_id, ALPN)).await {
                    Ok(Ok(conn)) => {
                        let _ = new_tx.send(Ok(conn));
                        return;
                    }
                    _ if Instant::now() > give_up => {
                        let _ = new_tx.send(Err("nobody is hosting that code".into()));
                        return;
                    }
                    _ => tokio::time::sleep(Duration::from_millis(700)).await,
                }
            }
        }
    });

    let mut next: Peer = HOST;
    let mut sure: HashMap<Peer, mpsc::UnboundedSender<Vec<u8>>> = HashMap::new();
    let res = loop {
        tokio::select! {
            Some(new) = new_rx.recv() => match new {
                Ok(conn) => {
                    let id = next;
                    next += 1;
                    let (tx, rx) = mpsc::unbounded_channel();
                    sure.insert(id, tx);
                    if let Ok(mut c) = conns.lock() {
                        c.insert(id, conn.clone());
                    }
                    let _ = events.send(LinkEvent::Joined(id));
                    tokio::spawn(serve(id, conn, rx, events.clone(), conns.clone()));
                }
                Err(e) => break Err(e),
            },
            cmd = cmds.recv() => match cmd {
                Some(Cmd::Send(to, lane, bytes)) => {
                    let conn = conns.lock().ok().and_then(|c| c.get(&to).cloned());
                    let Some(conn) = conn else { continue };
                    let fits = conn.max_datagram_size().is_some_and(|m| bytes.len() <= m);
                    if lane == Lane::Fast && fits {
                        let _ = conn.send_datagram(bytes.into());
                    } else if let Some(tx) = sure.get(&to) {
                        let _ = tx.send(bytes);
                    }
                }
                Some(Cmd::Drop(peer)) => {
                    sure.remove(&peer);
                }
                None => break Ok(()),
            },
        }
    };
    finder.abort();
    drop(sure);
    // A moment for goodbyes to go out before everything closes.
    tokio::time::sleep(Duration::from_millis(150)).await;
    let _ = tokio::time::timeout(Duration::from_secs(1), ep.close()).await;
    res
}

/// Move one connection's traffic until either side hangs up.
async fn serve(
    id: Peer,
    conn: Connection,
    mut out: mpsc::UnboundedReceiver<Vec<u8>>,
    events: std_mpsc::Sender<LinkEvent>,
    conns: Conns,
) {
    let writer = async {
        let Ok(mut s) = conn.open_uni().await else { return };
        while let Some(m) = out.recv().await {
            let len = (m.len() as u32).to_le_bytes();
            if s.write_all(&len).await.is_err() || s.write_all(&m).await.is_err() {
                return;
            }
        }
        let _ = s.finish();
        let _ = tokio::time::timeout(Duration::from_secs(2), s.stopped()).await;
    };
    let reader = async {
        let Ok(mut s) = conn.accept_uni().await else { return };
        loop {
            let mut len = [0; 4];
            if s.read_exact(&mut len).await.is_err() {
                return;
            }
            let len = u32::from_le_bytes(len) as usize;
            if len > MAX_MESSAGE {
                return;
            }
            let mut m = vec![0; len];
            if s.read_exact(&mut m).await.is_err() {
                return;
            }
            let _ = events.send(LinkEvent::Data(id, m));
        }
    };
    let datagrams = async {
        while let Ok(d) = conn.read_datagram().await {
            let _ = events.send(LinkEvent::Data(id, d.to_vec()));
        }
    };
    // Whichever ends first ends the connection.
    tokio::select! {
        _ = writer => {}
        _ = reader => {}
        _ = datagrams => {}
    }
    conn.close(VarInt::from_u32(0), b"bye");
    if let Ok(mut c) = conns.lock() {
        c.remove(&id);
    }
    let _ = events.send(LinkEvent::Left(id));
}
