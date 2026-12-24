//! Connection test for online play. Run it on two machines:
//!
//!     cargo run -p whey_net --example probe -- host
//!     cargo run -p whey_net --example probe -- join CODE
//!
//! Add `--relay` to both to forbid direct connections and prove the relays work.

use std::time::{Duration, Instant};

use whey_net::code::Code;
use whey_net::iroh_link::IrohLink;
use whey_net::link::{HOST, Lane, Link, LinkEvent};

const PINGS: u32 = 600;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let relay = args.iter().any(|a| a == "--relay");
    let host = args.first().is_some_and(|a| a == "host");
    let typed = args.get(1).filter(|a| !a.starts_with("--"));
    let code = match typed.map(|c| Code::parse(c)) {
        Some(Some(c)) => c,
        None if host => Code::random(),
        _ => {
            eprintln!("usage: probe host | probe join CODE");
            std::process::exit(2);
        }
    };
    let start = Instant::now();
    let at = || format!("[{:5.1}s]", start.elapsed().as_secs_f32());
    let how = if relay { " (relay only)" } else { "" };
    println!("{} {} {code}{how}", at(), if host { "hosting" } else { "joining" });
    let mut link = match (relay, host) {
        (true, _) => IrohLink::relay_only(&code, host),
        (false, true) => IrohLink::host(&code),
        (false, false) => IrohLink::join(&code),
    };
    let mut joined = false;
    let mut sent = 0;
    let mut trips: Vec<f32> = Vec::new();
    let mut last_send = Instant::now();
    loop {
        for e in link.poll() {
            match e {
                // The host echoes everything, on the lane its first byte asks for.
                LinkEvent::Data(p, m) if host => {
                    let lane = if m[0] == 0 { Lane::Fast } else { Lane::Sure };
                    link.send(p, lane, m);
                }
                LinkEvent::Data(_, m) if m[0] == 0 => {
                    let t = u64::from_le_bytes(std::array::from_fn(|i| m[i + 1]));
                    trips.push((start.elapsed().as_micros() as u64 - t) as f32 / 1000.0);
                }
                LinkEvent::Data(_, m) => println!("{} {} reliable bytes came back", at(), m.len()),
                e => {
                    println!("{} {e:?}", at());
                    match e {
                        LinkEvent::Joined(_) if !host => {
                            joined = true;
                            link.send(HOST, Lane::Sure, vec![1; 100_000]);
                        }
                        LinkEvent::Left(_) | LinkEvent::Failed(_) => return,
                        _ => {}
                    }
                }
            }
        }
        if joined && sent < PINGS && last_send.elapsed() > Duration::from_micros(16_600) {
            last_send = Instant::now();
            let mut m = vec![0; 60];
            m[1..9].copy_from_slice(&(start.elapsed().as_micros() as u64).to_le_bytes());
            link.send(HOST, Lane::Fast, m);
            sent += 1;
            if sent % 200 == 0 {
                println!("{} path (round trip ms, direct?): {:?}", at(), link.path(HOST));
            }
        } else if sent == PINGS && last_send.elapsed() > Duration::from_secs(1) {
            trips.sort_by(f32::total_cmp);
            let pick = |q: usize| trips.get(trips.len() * q / 100).copied().unwrap_or(f32::NAN);
            println!("{} {} of {PINGS} datagrams came back", at(), trips.len());
            println!("round trip: median {:.1} ms, 95% {:.1} ms, 99% {:.1} ms", pick(50), pick(95), pick(99));
            return;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}
