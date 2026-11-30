/* What Discord sharing keeps on disk. `discord.json` holds the lobby secret (reused so friends can come back to the same
lobby), whether sharing is on, and who may or may not fire memes. The refresh token goes to `discord.bin`, encrypted
with DPAPI so only this Windows user can read it. The guest side caches the previews hosts send in `discord-thumbs.json`. */
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::config;
use crate::error::AppResult;
use crate::native::dpapi;

/** Someone we decided about, by Discord user id, with the name and avatar they had when last seen. */
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Person {
    pub id: u64,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub avatar: String,
    /// Allowed people only: approval is needed again in every new call (otherwise it holds in any call).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub each_call: bool,
}
impl Person {
    pub fn new(id: u64, name: String, avatar: String) -> Self { Self { id, name, avatar, each_call: false } }
}

/** What the host decided about someone. */
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Permission { Always, EachCall, Blocked, Unknown }

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct DiscordStore {
    /// The join secret of our lobby; empty until sharing is turned on the first time.
    #[serde(default)]
    pub lobby_secret: String,
    /// The public party id Discord shows on the presence (not the secret).
    #[serde(default)]
    pub party_id: String,
    #[serde(default)]
    pub sharing: bool,
    #[serde(default)]
    pub allowed: Vec<Person>,
    #[serde(default)]
    pub blocked: Vec<Person>,
}
impl DiscordStore {
    fn path() -> PathBuf { config::data_dir().join("discord.json") }

    pub fn load() -> Self { config::read_or_quarantine(&Self::path(), |s| serde_json::from_str(s).ok()) }

    /// Writes the file; a failure is logged (a lost allowlist is worse than a noisy log).
    pub fn save(&self) {
        let written = serde_json::to_vec_pretty(self).map_err(Into::into).and_then(|bytes| config::write_atomic(&Self::path(), &bytes));
        if let Err(error) = written { eprintln!("[kawagiif] discord.json could not be saved: {error}"); }
    }

    /// Makes the lobby secret and party id the first time they're needed.
    pub fn ensure_lobby_ids(&mut self) {
        if self.lobby_secret.is_empty() { self.lobby_secret = uuid::Uuid::new_v4().simple().to_string(); }
        if self.party_id.is_empty() { self.party_id = uuid::Uuid::new_v4().simple().to_string(); }
    }

    pub fn permission(&self, id: u64) -> Permission {
        if let Some(person) = self.allowed.iter().find(|p| p.id == id) {
            return if person.each_call { Permission::EachCall } else { Permission::Always };
        }
        if self.blocked.iter().any(|p| p.id == id) { return Permission::Blocked; }
        Permission::Unknown
    }

    /// Records a decision; `Unknown` forgets the person, so they're asked about again next time.
    pub fn set_permission(&mut self, mut person: Person, permission: Permission) {
        self.allowed.retain(|p| p.id != person.id);
        self.blocked.retain(|p| p.id != person.id);
        person.each_call = permission == Permission::EachCall;
        match permission {
            Permission::Always | Permission::EachCall => self.allowed.push(person),
            Permission::Blocked => self.blocked.push(person),
            Permission::Unknown => {}
        }
    }

    /// Someone we know about, from either list.
    pub fn person(&self, id: u64) -> Option<&Person> { self.allowed.iter().chain(&self.blocked).find(|p| p.id == id) }

    /// Keeps a known person's name and avatar fresh; true when something changed (and the file needs saving).
    pub fn refresh_person(&mut self, id: u64, name: &str, avatar: &str) -> bool {
        let Some(person) = self.allowed.iter_mut().chain(self.blocked.iter_mut()).find(|p| p.id == id) else { return false; };
        let stale = (!name.is_empty() && person.name != name) || (!avatar.is_empty() && person.avatar != avatar);
        if stale {
            if !name.is_empty() { name.clone_into(&mut person.name); }
            if !avatar.is_empty() { avatar.clone_into(&mut person.avatar); }
        }
        stale
    }
}



/** Guest side: the previews hosts sent, per lobby secret, keyed `short-hash`, as base64 JPEG. */
#[derive(Serialize, Deserialize, Default, Debug)]
pub struct ThumbCache { #[serde(default)] pub lobbies: BTreeMap<String, BTreeMap<String, String>> }

/// Most previews kept per lobby, so a host that keeps changing memes can't grow the file forever.
const THUMBS_PER_LOBBY: usize = 120;

impl ThumbCache {
    fn path() -> PathBuf { config::data_dir().join("discord-thumbs.json") }

    pub fn load() -> Self { config::read_or_quarantine(&Self::path(), |s| serde_json::from_str(s).ok()) }

    pub fn save(&self) {
        let written = serde_json::to_vec(self).map_err(Into::into).and_then(|bytes| config::write_atomic(&Self::path(), &bytes));
        if let Err(error) = written { eprintln!("[kawagiif] discord-thumbs.json could not be saved: {error}"); }
    }

    pub fn get(&self, secret: &str, key: &str) -> Option<&String> { self.lobbies.get(secret)?.get(key) }

    /// The keys we hold for a lobby, to tell its host what not to send again.
    pub fn keys(&self, secret: &str) -> Vec<String> { self.lobbies.get(secret).map(|m| m.keys().cloned().collect()).unwrap_or_default() }

    /// Stores previews; returns whether anything new came in.
    pub fn insert(&mut self, secret: &str, thumbs: Vec<(String, String)>) -> bool {
        let lobby = self.lobbies.entry(secret.to_owned()).or_default();
        let mut changed = false;
        for (key, data) in thumbs {
            if lobby.get(&key) != Some(&data) { lobby.insert(key, data); changed = true; }
        }
        while lobby.len() > THUMBS_PER_LOBBY {
            let Some(first) = lobby.keys().next().cloned() else { break; };
            lobby.remove(&first);
        }
        changed
    }
}



fn token_path() -> PathBuf { config::data_dir().join("discord.bin") }

pub fn save_refresh_token(token: &str) -> AppResult<()> {
    let sealed = dpapi::protect(token.as_bytes()).ok_or_else(|| std::io::Error::other("DPAPI could not encrypt the token"))?;
    config::write_atomic(&token_path(), &sealed)
}

pub fn load_refresh_token() -> Option<String> {
    let sealed = std::fs::read(token_path()).ok()?;
    String::from_utf8(dpapi::unprotect(&sealed)?).ok().filter(|t| !t.is_empty())
}

pub fn forget_refresh_token() { let _ = std::fs::remove_file(token_path()); }



#[cfg(test)]
mod tests {
    use super::*;

    fn person(id: u64) -> Person { Person::new(id, format!("user {id}"), String::new()) }

    #[test]
    fn permissions_are_exclusive_and_can_be_forgotten() {
        let mut store = DiscordStore::default();
        assert_eq!(store.permission(1), Permission::Unknown);
        store.set_permission(person(1), Permission::Always);
        store.set_permission(person(2), Permission::Blocked);
        store.set_permission(person(3), Permission::EachCall);
        assert_eq!(store.permission(1), Permission::Always);
        assert_eq!(store.permission(2), Permission::Blocked);
        assert_eq!(store.permission(3), Permission::EachCall);
        store.set_permission(person(3), Permission::Always);
        assert_eq!(store.permission(3), Permission::Always);
        store.set_permission(person(1), Permission::Blocked);
        assert_eq!(store.permission(1), Permission::Blocked);
        assert_eq!(store.allowed.len(), 1);
        store.set_permission(person(1), Permission::Unknown);
        assert_eq!(store.permission(1), Permission::Unknown);
    }

    #[test]
    fn the_store_round_trips_and_old_files_load() {
        let mut store = DiscordStore::default();
        store.ensure_lobby_ids();
        store.sharing = true;
        store.set_permission(person(u64::MAX), Permission::EachCall);
        let json = serde_json::to_string(&store).unwrap();
        let back: DiscordStore = serde_json::from_str(&json).unwrap();
        assert_eq!(back.lobby_secret, store.lobby_secret);
        assert_eq!(back.allowed, store.allowed);
        assert_eq!(back.permission(u64::MAX), Permission::EachCall);
        assert!(back.sharing);
        let empty: DiscordStore = serde_json::from_str("{}").unwrap();
        assert!(!empty.sharing && empty.lobby_secret.is_empty());
        // a round-11 file: allowed people without a mode are allowed in any call
        let old: DiscordStore = serde_json::from_str(r#"{"allowed":[{"id":7,"name":"Dani"}],"blocked":[]}"#).unwrap();
        assert_eq!(old.permission(7), Permission::Always);
    }

    #[test]
    fn known_people_stay_fresh() {
        let mut store = DiscordStore::default();
        store.set_permission(person(1), Permission::Always);
        assert!(store.refresh_person(1, "Dani", "https://cdn/a.png"));
        assert!(!store.refresh_person(1, "Dani", "https://cdn/a.png"));
        assert!(!store.refresh_person(2, "Nobody", ""));
        assert_eq!(store.person(1).map(|p| p.avatar.as_str()), Some("https://cdn/a.png"));
    }

    #[test]
    fn the_thumb_cache_is_capped_per_lobby() {
        let mut cache = ThumbCache::default();
        let thumbs = (0..THUMBS_PER_LOBBY + 10).map(|i| (format!("{i:08x}-0000"), "x".to_owned())).collect();
        assert!(cache.insert("secret", thumbs));
        assert_eq!(cache.keys("secret").len(), THUMBS_PER_LOBBY);
        assert!(!cache.insert("secret", vec![(format!("{:08x}-0000", THUMBS_PER_LOBBY + 9), "x".to_owned())]));
    }
}
