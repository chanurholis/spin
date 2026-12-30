//! What the desktop's modules take from parts of the app a phone doesn't have (its proxy
//! setting, its request loop, its webview processes), under the names they use for it.

pub mod backend;
pub mod cache;
pub mod link;
pub mod proxy;
pub mod transfer;
pub mod turnstile;
pub mod vault;
