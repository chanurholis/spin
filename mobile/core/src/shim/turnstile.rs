//! The lyrics server's human check runs in a window of its own on the desktop. The phone
//! apps don't show it: they go through the lyrics cache, which doesn't ask for it.

use std::path::PathBuf;

pub fn obtain(_: PathBuf) -> anyhow::Result<String> {
    anyhow::bail!("no human check in the phone apps")
}
