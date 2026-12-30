//! A phone's side of the core, for the tests.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};

use spin_core::api::{CoreConfig, Platform, SpinCore};

#[derive(Default)]
pub struct Phone(Mutex<HashMap<String, Vec<u8>>>);

impl Platform for Phone {
    fn secret(&self, name: String) -> Option<Vec<u8>> {
        self.0.lock().unwrap().get(&name).cloned()
    }

    fn set_secret(&self, name: String, value: Vec<u8>) -> bool {
        self.0.lock().unwrap().insert(name, value);
        true
    }

    fn delete_secret(&self, name: String) {
        self.0.lock().unwrap().remove(&name);
    }

    fn log(&self, warning: bool, line: String) {
        eprintln!("{} {line}", if warning { "W" } else { "I" });
    }
}

pub fn core(dir: &Path, aac_only: bool) -> Arc<SpinCore> {
    let at = |sub: &str| dir.join(sub).to_string_lossy().into_owned();
    let config = CoreConfig { data_dir: at("data"), downloads_dir: at("downloads"), language: "id-ID".into(), country: "ID".into(), aac_only };
    SpinCore::new(config, Arc::new(Phone::default()))
}
