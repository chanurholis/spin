//! Secrets (the sign-in, the sources, the ListenBrainz token) in the phone's own store:
//! Keychain on iOS, a file under a Keystore key on Android, both behind [`Platform`].

use std::path::Path;
use std::sync::{Arc, RwLock};

use crate::api::Platform;

static STORE: RwLock<Option<Arc<dyn Platform>>> = RwLock::new(None);

pub fn init(platform: Arc<dyn Platform>) {
    *STORE.write().unwrap_or_else(|e| e.into_inner()) = Some(platform);
}

fn store() -> Option<Arc<dyn Platform>> {
    STORE.read().unwrap_or_else(|e| e.into_inner()).clone()
}

pub fn get(name: &str, _: &Path) -> Option<Vec<u8>> {
    store()?.secret(name.to_owned())
}

pub fn set(name: &str, _: &Path, secret: &[u8]) -> anyhow::Result<()> {
    let store = store().ok_or_else(|| anyhow::anyhow!("no credential store"))?;
    anyhow::ensure!(store.set_secret(name.to_owned(), secret.to_vec()), "the phone's credential store refused to save");
    Ok(())
}

pub fn delete(name: &str, _: &Path) {
    if let Some(store) = store() {
        store.delete_secret(name.to_owned());
    }
}
