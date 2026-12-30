use chrono::{Duration, Local, NaiveDate};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

const MAX_RETAINED_DAYS: usize = 90;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(default)]
pub struct DailyReport {
    pub date: String,
    pub likes: u64,
    pub follows: u64,
    pub gifts: u64,
    pub diamonds: u64,
    pub shares: u64,
    pub joins: u64,
    pub live_duration_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
#[serde(default)]
pub struct ReportTotals {
    pub likes: u64,
    pub follows: u64,
    pub gifts: u64,
    pub diamonds: u64,
    pub shares: u64,
    pub joins: u64,
    pub live_duration_secs: u64,
    pub active_days: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ReportsSummary {
    pub today: DailyReport,
    pub week_totals: ReportTotals,
    pub month_totals: ReportTotals,
    pub daily_7d: Vec<DailyReport>,
    pub daily_30d: Vec<DailyReport>,
    pub is_live_tracking: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct ReportsStore {
    pub days: BTreeMap<String, DailyReport>,
    #[serde(skip)]
    live_last_flush: Option<Instant>,
    #[serde(skip)]
    dirty: bool,
}

pub fn today_key() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

pub fn reports_file_path(data_dir: &Path) -> PathBuf {
    data_dir.join("reports.json")
}

pub fn format_duration_hms(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h}j {m:02}m {s:02}d")
    } else if m > 0 {
        format!("{m}m {s:02}d")
    } else {
        format!("{s}d")
    }
}

impl ReportsStore {
    pub fn load_from_dir(data_dir: &Path) -> Self {
        let path = reports_file_path(data_dir);
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(mut store) = serde_json::from_str::<ReportsStore>(&raw) {
                store.prune();
                return store;
            }
        }
        Self::default()
    }

    pub fn save_to_dir(&mut self, data_dir: &Path) {
        self.prune();
        if fs::create_dir_all(data_dir).is_ok() {
            let path = reports_file_path(data_dir);
            let tmp = path.with_extension("json.tmp");
            if let Ok(json) = serde_json::to_string_pretty(self) {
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

    pub fn is_live_tracking(&self) -> bool {
        self.live_last_flush.is_some()
    }

    pub fn set_live_tracking(&mut self, active: bool, now: Instant) {
        if active {
            if self.live_last_flush.is_none() {
                self.live_last_flush = Some(now);
            }
        } else {
            self.accrue_live_duration_at(now, &today_key());
            self.live_last_flush = None;
        }
    }

    pub fn accrue_live_duration(&mut self) -> u64 {
        self.accrue_live_duration_at(Instant::now(), &today_key())
    }

    pub fn accrue_live_duration_at(&mut self, now: Instant, date_key: &str) -> u64 {
        let Some(last) = self.live_last_flush else {
            return 0;
        };
        let elapsed = now.saturating_duration_since(last).as_secs();
        if elapsed == 0 {
            return 0;
        }
        let entry = self.day_mut(date_key);
        entry.live_duration_secs = entry.live_duration_secs.saturating_add(elapsed);
        // Advance only by whole accrued seconds so sub-second ticks aren't discarded.
        self.live_last_flush = Some(last + std::time::Duration::from_secs(elapsed));
        self.dirty = true;
        elapsed
    }

    fn day_mut(&mut self, date_key: &str) -> &mut DailyReport {
        if !self.days.contains_key(date_key) {
            self.days.insert(
                date_key.to_string(),
                DailyReport {
                    date: date_key.to_string(),
                    ..Default::default()
                },
            );
            self.prune();
        }
        self.days.get_mut(date_key).expect("inserted")
    }

    pub fn record_likes(&mut self, delta: u64) {
        if delta == 0 {
            return;
        }
        self.record_likes_on(&today_key(), delta);
    }

    pub fn record_likes_on(&mut self, date_key: &str, delta: u64) {
        if delta == 0 {
            return;
        }
        let d = self.day_mut(date_key);
        d.likes = d.likes.saturating_add(delta);
        self.dirty = true;
    }

    pub fn record_join(&mut self) {
        self.record_join_on(&today_key());
    }

    pub fn record_join_on(&mut self, date_key: &str) {
        self.day_mut(date_key).joins = self.day_mut(date_key).joins.saturating_add(1);
        self.dirty = true;
    }

    pub fn record_follow(&mut self) {
        self.record_follow_on(&today_key());
    }

    pub fn record_follow_on(&mut self, date_key: &str) {
        self.day_mut(date_key).follows = self.day_mut(date_key).follows.saturating_add(1);
        self.dirty = true;
    }

    pub fn record_share(&mut self) {
        self.record_share_on(&today_key());
    }

    pub fn record_share_on(&mut self, date_key: &str) {
        self.day_mut(date_key).shares = self.day_mut(date_key).shares.saturating_add(1);
        self.dirty = true;
    }

    pub fn record_gift(&mut self, count: u64, diamonds: u64) {
        self.record_gift_on(&today_key(), count, diamonds);
    }

    pub fn record_gift_on(&mut self, date_key: &str, count: u64, diamonds: u64) {
        let d = self.day_mut(date_key);
        d.gifts = d.gifts.saturating_add(count.max(1));
        d.diamonds = d.diamonds.saturating_add(diamonds);
        self.dirty = true;
    }

    pub fn reset_today(&mut self) {
        let key = today_key();
        self.days.insert(
            key.clone(),
            DailyReport {
                date: key,
                ..Default::default()
            },
        );
        if self.live_last_flush.is_some() {
            self.live_last_flush = Some(Instant::now());
        }
        self.dirty = true;
    }

    pub fn prune(&mut self) {
        while self.days.len() > MAX_RETAINED_DAYS {
            if let Some(oldest) = self.days.keys().next().cloned() {
                self.days.remove(&oldest);
            } else {
                break;
            }
        }
    }

    pub fn summary(&self) -> ReportsSummary {
        let today = Local::now().date_naive();
        let live_bonus = self
            .live_last_flush
            .map(|t| Instant::now().saturating_duration_since(t).as_secs())
            .unwrap_or(0);
        self.summary_for_date(today, live_bonus)
    }

    pub fn summary_for_date(&self, anchor: NaiveDate, live_bonus_secs: u64) -> ReportsSummary {
        let build_window = |n: i64| -> Vec<DailyReport> {
            let mut out = Vec::with_capacity(n as usize);
            for offset in (0..n).rev() {
                let d = anchor - Duration::days(offset);
                let key = d.format("%Y-%m-%d").to_string();
                let mut item = self.days.get(&key).cloned().unwrap_or_else(|| DailyReport {
                    date: key.clone(),
                    ..Default::default()
                });
                if offset == 0 && live_bonus_secs > 0 {
                    item.live_duration_secs = item.live_duration_secs.saturating_add(live_bonus_secs);
                }
                out.push(item);
            }
            out
        };

        let daily_30d = build_window(30);
        let daily_7d = daily_30d[daily_30d.len().saturating_sub(7)..].to_vec();
        let today = daily_30d.last().cloned().unwrap_or_else(|| DailyReport {
            date: anchor.format("%Y-%m-%d").to_string(),
            ..Default::default()
        });

        let sum_totals = |slice: &[DailyReport]| -> ReportTotals {
            let mut t = ReportTotals::default();
            for r in slice {
                t.likes = t.likes.saturating_add(r.likes);
                t.follows = t.follows.saturating_add(r.follows);
                t.gifts = t.gifts.saturating_add(r.gifts);
                t.diamonds = t.diamonds.saturating_add(r.diamonds);
                t.shares = t.shares.saturating_add(r.shares);
                t.joins = t.joins.saturating_add(r.joins);
                t.live_duration_secs = t.live_duration_secs.saturating_add(r.live_duration_secs);
                if r.likes > 0
                    || r.follows > 0
                    || r.gifts > 0
                    || r.shares > 0
                    || r.joins > 0
                    || r.live_duration_secs > 0
                {
                    t.active_days += 1;
                }
            }
            t
        };

        ReportsSummary {
            today,
            week_totals: sum_totals(&daily_7d),
            month_totals: sum_totals(&daily_30d),
            daily_7d,
            daily_30d,
            is_live_tracking: self.live_last_flush.is_some(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregates_7d_and_30d_and_includes_live_bonus() {
        let mut store = ReportsStore::default();
        let anchor = NaiveDate::from_ymd_opt(2026, 12, 29).unwrap();
        store.record_likes_on("2026-12-29", 500);
        store.record_follow_on("2026-12-29", );
        store.record_gift_on("2026-12-28", 3, 120);
        store.record_share_on("2026-12-20");
        store.record_join_on("2026-12-20");

        let s = store.summary_for_date(anchor, 90);
        assert_eq!(s.daily_7d.len(), 7);
        assert_eq!(s.daily_30d.len(), 30);
        assert_eq!(s.today.likes, 500);
        assert_eq!(s.today.follows, 1);
        assert_eq!(s.today.live_duration_secs, 90);
        assert_eq!(s.week_totals.likes, 500);
        assert_eq!(s.week_totals.gifts, 3);
        assert_eq!(s.week_totals.diamonds, 120);
        assert_eq!(s.week_totals.shares, 0);
        assert_eq!(s.week_totals.active_days, 2);
        assert_eq!(s.month_totals.shares, 1);
        assert_eq!(s.month_totals.joins, 1);
        assert_eq!(s.month_totals.active_days, 3);
    }

    #[test]
    fn prunes_entries_older_than_90_days() {
        let mut store = ReportsStore::default();
        let start = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        for i in 0..105 {
            let d = (start + Duration::days(i)).format("%Y-%m-%d").to_string();
            store.record_likes_on(&d, 1);
        }
        assert_eq!(store.days.len(), MAX_RETAINED_DAYS);
        assert!(!store.days.contains_key("2026-01-01"));
        assert!(store.days.contains_key(&(start + Duration::days(104)).format("%Y-%m-%d").to_string()));
    }

    #[test]
    fn accrues_live_duration_preserving_subsecond_remainder() {
        let mut store = ReportsStore::default();
        let today = today_key();
        let t0 = Instant::now();
        store.set_live_tracking(true, t0);
        let t1 = t0 + std::time::Duration::from_millis(2600);
        assert_eq!(store.accrue_live_duration_at(t1, &today), 2);
        let t2 = t0 + std::time::Duration::from_millis(3200);
        assert_eq!(store.accrue_live_duration_at(t2, &today), 1);
        assert_eq!(store.days.get(&today).unwrap().live_duration_secs, 3);
        store.set_live_tracking(false, t0 + std::time::Duration::from_millis(5200));
        assert_eq!(store.days.get(&today).unwrap().live_duration_secs, 5);
        assert!(!store.is_live_tracking());
    }
}
