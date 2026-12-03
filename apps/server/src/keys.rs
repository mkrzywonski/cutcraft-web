//! Program access keys (spec §14.2): made in Settings → AI tools and shown there once, for a
//! program such as an AI tool. Keys are stored hashed.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::SystemTime;

use cutcraft_web_core::journal::write_atomic;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub fn random_hex(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    getrandom::fill(&mut buf).expect("the system's random number source works");
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

fn hash(secret: &str) -> String {
    format!("{:x}", Sha256::digest(secret.as_bytes()))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Key {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty", default)]
    pub hash: String,
    pub created: u64,
    pub approved_by: String,
    /// The user it belongs to and acts as; `None` for keys approved in open mode.
    #[serde(default)]
    pub user: Option<String>,
    /// That user's credentials value when the key was approved or adopted: the key works only
    /// while it is still theirs (`Users::for_key`).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub credentials: String,
}

pub struct Keys {
    path: PathBuf,
    /// The keys, and the file's modification time when they were read: the file is read again
    /// when it changes, so a command-line change shows here too.
    keys: Mutex<(Vec<Key>, Option<SystemTime>)>,
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

fn read(path: &Path) -> std::io::Result<(Vec<Key>, Option<SystemTime>)> {
    let stamp = modified(path);
    match std::fs::read(path) {
        Ok(bytes) => Ok((
            serde_json::from_slice(&bytes).map_err(std::io::Error::other)?,
            stamp,
        )),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok((Vec::new(), None)),
        Err(e) => Err(e),
    }
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

impl Keys {
    pub fn open(private: &Path) -> std::io::Result<Self> {
        std::fs::create_dir_all(private)?;
        let path = private.join("keys.json");
        let keys = read(&path)?;
        Ok(Self {
            path,
            keys: Mutex::new(keys),
        })
    }

    /// The current keys, read again if the file changed. A file that can't be read leaves no
    /// key working.
    fn current(&self) -> MutexGuard<'_, (Vec<Key>, Option<SystemTime>)> {
        let mut guard = self.keys.lock().unwrap_or_else(|p| p.into_inner());
        if modified(&self.path) != guard.1 {
            *guard = read(&self.path).unwrap_or((Vec::new(), None));
        }
        guard
    }

    fn save(&self, keys: &mut (Vec<Key>, Option<SystemTime>)) -> std::io::Result<()> {
        let bytes = serde_json::to_vec_pretty(&keys.0).map_err(std::io::Error::other)?;
        write_atomic(&self.path, &bytes)?;
        keys.1 = modified(&self.path);
        Ok(())
    }

    /// A key made on the web interface and shown there once. Returns the key.
    pub fn create(
        &self,
        name: &str,
        by: &str,
        user: Option<(&str, &str)>,
    ) -> std::io::Result<String> {
        let secret = random_hex(32);
        let mut keys = self.current();
        keys.0.push(Key {
            id: random_hex(6),
            name: name.to_owned(),
            hash: hash(&secret),
            created: now(),
            approved_by: by.to_owned(),
            user: user.map(|(name, _)| name.to_owned()),
            credentials: user.map(|(_, c)| c.to_owned()).unwrap_or_default(),
        });
        self.save(&mut keys)?;
        Ok(secret)
    }

    /// The key a program presented, if it is a current one.
    pub fn check(&self, presented: &str) -> Option<Key> {
        let hashed = hash(presented);
        self.current().0.iter().find(|k| k.hash == hashed).cloned()
    }

    pub fn list(&self) -> Vec<Key> {
        self.current()
            .0
            .iter()
            .map(|k| Key {
                hash: String::new(),
                credentials: String::new(),
                ..k.clone()
            })
            .collect()
    }

    /// Removes every key of `user` (removed, or their password changed: spec §14.1).
    pub fn remove_user(&self, user: &str) -> std::io::Result<()> {
        let mut keys = self.current();
        keys.0.retain(|k| k.user.as_deref() != Some(user));
        self.save(&mut keys)
    }

    /// When the first user is created: open-mode keys to keep now belong to that user, and the
    /// rest are removed.
    pub fn adopt(&self, keep: &[String], user: &str, credentials: &str) -> std::io::Result<()> {
        let mut keys = self.current();
        keys.0.retain(|k| keep.contains(&k.id));
        for key in keys.0.iter_mut() {
            key.user = Some(user.to_owned());
            key.credentials = credentials.to_owned();
        }
        self.save(&mut keys)
    }

    pub fn remove(&self, id: &str) -> std::io::Result<bool> {
        let mut keys = self.current();
        let before = keys.0.len();
        keys.0.retain(|k| k.id != id);
        if keys.0.len() == before {
            return Ok(false);
        }
        self.save(&mut keys)?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_shown_once_and_stored_hashed() {
        let dir = tempfile::tempdir().unwrap();
        let keys = Keys::open(dir.path()).unwrap();
        let key = keys.create("Claude Desktop", "browser", None).unwrap();
        assert_eq!(keys.check(&key).unwrap().name, "Claude Desktop");
        assert!(keys.check("not a key").is_none());

        // Keys survive a restart, stored hashed.
        let stored = std::fs::read_to_string(dir.path().join("keys.json")).unwrap();
        assert!(!stored.contains(&key));
        let reopened = Keys::open(dir.path()).unwrap();
        let id = reopened.check(&key).unwrap().id;
        assert!(reopened.remove(&id).unwrap());
        assert!(reopened.check(&key).is_none());
    }
}
