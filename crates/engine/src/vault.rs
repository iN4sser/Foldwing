//! Passwords and sign-ins. They live in the system's own safe storage: Windows Credential Manager,
//! the macOS Keychain, or the Secret Service on Linux. Foldwing never writes them anywhere else.
use crate::store::Res;
use std::collections::HashMap;
use std::sync::Mutex;

pub trait Vault: Send + Sync {
    fn get(&self, key: &str) -> Res<Option<String>>;
    fn set(&self, key: &str, secret: &str) -> Res<()>;
    fn remove(&self, key: &str);
}

/// Windows takes no more than 2560 bytes at once, and Microsoft's sign-ins can be longer.
const PIECE: usize = 2000;
pub struct System;
fn entry(key: &str, i: usize) -> Res<keyring::Entry> {
    let key = if i == 0 { key.to_string() } else { format!("{key}#{i}") };
    keyring::Entry::new("Foldwing", &key).map_err(locked)
}
fn locked(e: keyring::Error) -> String {
    log::warn!("safe storage: {e}");
    "no-vault".into()
}
impl Vault for System {
    fn get(&self, key: &str) -> Res<Option<String>> {
        let mut all = vec![];
        for i in 0.. {
            match entry(key, i)?.get_secret() {
                Ok(b) => {
                    let more = b.len() == PIECE;
                    all.extend(b);
                    if !more {
                        break;
                    }
                }
                Err(keyring::Error::NoEntry) if i == 0 => return Ok(None),
                Err(keyring::Error::NoEntry) => break,
                Err(e) => return Err(locked(e)),
            }
        }
        Ok(String::from_utf8(all).ok())
    }
    fn set(&self, key: &str, secret: &str) -> Res<()> {
        let b = secret.as_bytes();
        let pieces = b.len() / PIECE + 1;
        for i in 0..pieces {
            entry(key, i)?.set_secret(&b[i * PIECE..((i + 1) * PIECE).min(b.len())]).map_err(locked)?;
        }
        let _ = entry(key, pieces)?.delete_credential();
        Ok(())
    }
    fn remove(&self, key: &str) {
        for i in 0..20 {
            if !entry(key, i).is_ok_and(|e| e.delete_credential().is_ok()) {
                break;
            }
        }
    }
}
/// Forgets everything when the program ends. For tests and the preview.
#[derive(Default)]
pub struct Memory(Mutex<HashMap<String, String>>);
impl Vault for Memory {
    fn get(&self, key: &str) -> Res<Option<String>> {
        Ok(self.0.lock().unwrap().get(key).cloned())
    }
    fn set(&self, key: &str, secret: &str) -> Res<()> {
        self.0.lock().unwrap().insert(key.into(), secret.into());
        Ok(())
    }
    fn remove(&self, key: &str) {
        self.0.lock().unwrap().remove(key);
    }
}
