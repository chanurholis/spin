//! What's playing around the phone: the desktop's signature and lookup, fed from the
//! microphone the apps record.

use std::time::Instant;

#[path = "../../../src/recognize/shazam.rs"]
pub mod shazam;
#[path = "../../../src/recognize/signature.rs"]
pub mod signature;

/// The reasons `shazam.rs` can give.
#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    Offline,
    NoAnswer,
    RateLimited(Instant),
}
