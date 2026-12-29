use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

const MAX_PERSISTED_GIFTERS: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GifterRecord {
    pub user: String,
    pub total_coins: u64,
    pub total_gifts: u64,
    pub last_gift_name: Option<String>,
    pub last_gift_at: DateTime<Utc>,
    #[serde(default)]
    pub simulated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(default)]
pub struct GiftersSnapshot {
    pub top_gifter_no1: Option<GifterRecord>,
    pub leaderboard: Vec<GifterRecord>,
    pub total_users: usize,
    pub total_coins_all: u64,
    pub total_gifts_all: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct GiftersStore {
    pub records: HashMap<String, GifterRecord>,
    #[serde(skip)]
    dirty: bool,
}

pub fn gifters_file_path(data_dir: &Path) -> PathBuf {
    data_dir.join("gifters.json")
}

impl GiftersStore {
    fn key(name: &str) -> String {
        name.trim().to_ascii_lowercase()
    }

    pub fn load_from_dir(data_dir: &Path) -> Self {
        let path = gifters_file_path(data_dir);
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut store) = serde_json::from_str::<GiftersStore>(&raw) {
                store.prune();
                return store;
            }
        }
        Self::default()
    }

    pub fn save_to_dir(&mut self, data_dir: &Path) {
        self.prune();
        if fs::create_dir_all(data_dir).is_ok() {
            let path = gifters_file_path(data_dir);
            let tmp = path.with_extension("json.tmp");
            // Exclude simulated-only records from persistent file so real totals stay clean.
            let persisted = GiftersStore {
                records: self
                    .records
                    .iter()
                    .filter(|(_, r)| !r.simulated)
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect(),
                dirty: false,
            };
            if let Ok(json) = serde_json::to_string_pretty(&persisted) {
                if fs::write(&tmp, json).is_ok() {
                    let _ = fs::rename(tmp, path);
                    self.dirty = false;
                }
            }
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.dirty
    }

    pub fn record_gift(
        &mut self,
        user: &str,
        gift_name: Option<&str>,
        coins: u64,
        count: u64,
        simulated: bool,
    ) {
        let display = user.trim();
        let k = Self::key(display);
        if k.is_empty() {
            return;
        }
        let add_coins = coins;
        let add_gifts = count.max(1);
        let now = Utc::now();

        if self.records.len() >= MAX_PERSISTED_GIFTERS && !self.records.contains_key(&k) {
            if let Some(min_k) = self
                .records
                .iter()
                .min_by_key(|(_, v)| v.total_coins)
                .map(|(rk, _)| rk.clone())
            {
                self.records.remove(&min_k);
            }
        }

        let entry = self.records.entry(k).or_insert_with(|| GifterRecord {
            user: display.to_string(),
            total_coins: 0,
            total_gifts: 0,
            last_gift_name: None,
            last_gift_at: now,
            simulated,
        });
        entry.user = display.to_string();
        entry.total_coins = entry.total_coins.saturating_add(add_coins);
        entry.total_gifts = entry.total_gifts.saturating_add(add_gifts);
        if let Some(gn) = gift_name.map(str::trim).filter(|s| !s.is_empty()) {
            entry.last_gift_name = Some(gn.to_string());
        }
        entry.last_gift_at = now;
        if !simulated {
            entry.simulated = false;
            self.dirty = true;
        }
    }

    pub fn remove_user(&mut self, user: &str) {
        let k = Self::key(user);
        if self.records.remove(&k).is_some() {
            self.dirty = true;
        }
    }

    pub fn clear_all(&mut self) {
        self.records.clear();
        self.dirty = true;
    }

    pub fn clear_simulated(&mut self) {
        self.records.retain(|_, v| !v.simulated);
    }

    pub fn prune(&mut self) {
        while self.records.len() > MAX_PERSISTED_GIFTERS {
            if let Some(min_k) = self
                .records
                .iter()
                .min_by_key(|(_, v)| v.total_coins)
                .map(|(rk, _)| rk.clone())
            {
                self.records.remove(&min_k);
            } else {
                break;
            }
        }
    }

    pub fn is_top_gifter_no1(&self, user: &str) -> bool {
        self.is_top_gifter_in_rank(user, 1)
    }

    pub fn is_top_gifter_in_rank(&self, user: &str, max_rank: usize) -> bool {
        let limit = max_rank.clamp(1, 20);
        let key = Self::key(user);
        if key.is_empty() {
            return false;
        }
        self.sorted_vec(limit)
            .into_iter()
            .any(|r| r.total_coins > 0 && Self::key(&r.user) == key)
    }

    /// Seeds realistic simulated gifters (marked `simulated = true`, never saved to `gifters.json`).
    pub fn simulate_batch(&mut self) {
        let samples = [
            ("SultanValo", "Galaxy", 1000u64, 2u64),
            ("NadiaChan", "Hand Heart", 499, 2),
            ("RizkyGaming", "Doughnut", 180, 6),
            ("DimasFPS", "Confetti", 100, 3),
            ("Tasha_ID", "Rose", 35, 7),
            ("BudiSantuy", "Finger Heart", 25, 5),
        ];
        for (user, gift, coins, count) in samples {
            self.record_gift(user, Some(gift), coins, count, true);
        }
    }

    pub fn top_gifter_no1(&self) -> Option<GifterRecord> {
        self.sorted_vec(1).into_iter().next().filter(|r| r.total_coins > 0)
    }

    pub fn sorted_vec(&self, limit: usize) -> Vec<GifterRecord> {
        let mut items: Vec<GifterRecord> = self.records.values().cloned().collect();
        items.sort_by(|a, b| {
            b.total_coins
                .cmp(&a.total_coins)
                .then_with(|| b.total_gifts.cmp(&a.total_gifts))
                .then_with(|| a.user.to_ascii_lowercase().cmp(&b.user.to_ascii_lowercase()))
        });
        items.truncate(limit);
        items
    }

    pub fn snapshot(&self, limit: usize) -> GiftersSnapshot {
        let leaderboard = self.sorted_vec(limit.clamp(1, 100));
        let top_gifter_no1 = leaderboard.first().cloned().filter(|r| r.total_coins > 0);
        let total_coins_all = self.records.values().map(|r| r.total_coins).sum();
        let total_gifts_all = self.records.values().map(|r| r.total_gifts).sum();
        GiftersSnapshot {
            top_gifter_no1,
            leaderboard,
            total_users: self.records.len(),
            total_coins_all,
            total_gifts_all,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_accumulated_coins_and_identifies_top_no1() {
        let mut store = GiftersStore::default();
        assert!(!store.is_top_gifter_no1("Alice"));

        store.record_gift("Alice", Some("Rose"), 5, 5, false);
        store.record_gift("Bob", Some("Doughnut"), 30, 1, false);
        store.record_gift("Alice", Some("Finger Heart"), 40, 8, false);
        store.record_gift("Cara", Some("Galaxy"), 20, 1, false);
        store.record_gift("Dan", Some("Rose"), 10, 2, false);

        assert!(store.is_top_gifter_no1("alice"));
        assert!(!store.is_top_gifter_no1("Bob"));
        assert!(store.is_top_gifter_in_rank("Bob", 3));
        assert!(store.is_top_gifter_in_rank("cara", 3));
        assert!(!store.is_top_gifter_in_rank("Dan", 3));
        assert!(store.is_top_gifter_in_rank("Dan", 4));

        let snap = store.snapshot(10);
        assert_eq!(snap.top_gifter_no1.as_ref().unwrap().user, "Alice");
        assert_eq!(snap.top_gifter_no1.as_ref().unwrap().total_coins, 45);
        assert_eq!(snap.top_gifter_no1.as_ref().unwrap().total_gifts, 13);
        assert_eq!(snap.total_coins_all, 105);
        assert_eq!(snap.total_users, 4);

        store.simulate_batch();
        assert!(store.records.values().any(|r| r.simulated));
        store.clear_simulated();
        assert!(!store.records.values().any(|r| r.simulated));
    }
}
