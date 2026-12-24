//! What the game needs from a network, so the netcode can run over iroh or a simulated one.

/// A connection, numbered by whoever holds it. To a guest the host is always [`HOST`].
pub type Peer = u32;
pub const HOST: Peer = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lane {
    /// Sent once, may be lost or reordered. Every tick's input goes this way.
    Fast,
    /// Arrives, in order.
    Sure,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkEvent {
    /// The host's code can now be found by guests.
    Online,
    Joined(Peer),
    Data(Peer, Vec<u8>),
    Left(Peer),
    /// The link can't be used at all: no network, or nobody answers to that code.
    Failed(String),
}

pub trait Link: Send + Sync {
    fn send(&mut self, to: Peer, lane: Lane, bytes: Vec<u8>);
    fn poll(&mut self) -> Vec<LinkEvent>;
    /// Hang up on one peer, once what's already queued for it has gone out.
    fn drop_peer(&mut self, peer: Peer);
    /// Round-trip time to a peer in ms, and whether the connection is direct (not relayed).
    fn path(&self, peer: Peer) -> Option<(u32, bool)>;
}
