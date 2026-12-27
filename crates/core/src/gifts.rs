use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TikTokGiftItem {
    pub id: u64,
    pub name: String,
    pub diamond_count: u64,
    #[serde(default)]
    pub icon_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GiftCatalog {
    pub gifts: Vec<TikTokGiftItem>,
    pub source: String, // "live" | "cache" | "builtin"
    pub updated_at: String,
}

fn cache_path(data_dir: &Path) -> PathBuf {
    data_dir.join("gifts_cache.json")
}

pub fn builtin_gifts() -> Vec<TikTokGiftItem> {
    let items: &[(&str, u64)] = &[
        ("Rose", 1),
        ("TikTok", 1),
        ("Heart Me", 1),
        ("Ice Cream Cone", 1),
        ("GG", 1),
        ("Finger Heart", 5),
        ("Mic", 5),
        ("Rosa", 10),
        ("Perfume", 20),
        ("Doughnut", 30),
        ("Hand Hearts", 100),
        ("Confetti", 100),
        ("Paper Crane", 99),
        ("Cap", 99),
        ("Sunglasses", 199),
        ("Love Bang", 250),
        ("Corgi", 299),
        ("Boxing Gloves", 299),
        ("Money Gun", 500),
        ("Swan", 699),
        ("Galaxy", 1000),
        ("Shooting Stars", 1580),
        ("Whale Diving", 2150),
        ("Motorcycle", 2988),
        ("Private Jet", 4888),
        ("Unicorn Fantasy", 5000),
        ("Sports Car", 7000),
        ("Interstellar", 10000),
        ("Castle Fantasy", 20000),
        ("Lion", 29999),
        ("TikTok Universe", 44999),
    ];
    items
        .iter()
        .enumerate()
        .map(|(idx, (name, coins))| TikTokGiftItem {
            id: (idx + 1) as u64,
            name: (*name).to_string(),
            diamond_count: *coins,
            icon_url: None,
        })
        .collect()
}

pub fn load_catalog(data_dir: &Path) -> GiftCatalog {
    let path = cache_path(data_dir);
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(mut cat) = serde_json::from_str::<GiftCatalog>(&raw) {
            if !cat.gifts.is_empty() {
                cat.source = "cache".to_string();
                return cat;
            }
        }
    }
    GiftCatalog {
        gifts: builtin_gifts(),
        source: "builtin".to_string(),
        updated_at: Utc::now().to_rfc3339(),
    }
}

fn save_catalog(data_dir: &Path, catalog: &GiftCatalog) {
    if fs::create_dir_all(data_dir).is_ok() {
        let path = cache_path(data_dir);
        let tmp = path.with_extension("json.tmp");
        if let Ok(json) = serde_json::to_string(catalog) {
            if fs::write(&tmp, json).is_ok() {
                let _ = fs::rename(tmp, path);
            }
        }
    }
}

pub fn parse_gift_list_json(raw: &str) -> Result<Vec<TikTokGiftItem>, String> {
    let val: serde_json::Value =
        serde_json::from_str(raw).map_err(|e| format!("Invalid gift JSON: {e}"))?;
    let arr = val
        .pointer("/data/gifts")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "Missing data.gifts array in TikTok response".to_string())?;

    // Deduplicate by lowercase name, preferring panel-displayed or lower-cost variant.
    let mut map: HashMap<String, (bool, TikTokGiftItem)> = HashMap::new();
    for g in arr {
        let name = g
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        if name.is_empty() {
            continue;
        }
        let id = g.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
        let diamond_count = g
            .get("diamond_count")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let icon_url = g
            .pointer("/image/url_list/0")
            .or_else(|| g.pointer("/icon/url_list/0"))
            .and_then(|v| v.as_str())
            .map(str::to_string);
        let displayed = g
            .get("is_displayed_on_panel")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);

        let key = name.to_ascii_lowercase();
        let entry = TikTokGiftItem {
            id,
            name: name.to_string(),
            diamond_count,
            icon_url,
        };
        match map.get(&key) {
            None => {
                map.insert(key, (displayed, entry));
            }
            Some((prev_disp, prev_item)) => {
                let replace = (displayed && !prev_disp)
                    || (displayed == *prev_disp && entry.diamond_count < prev_item.diamond_count);
                if replace {
                    map.insert(key, (displayed, entry));
                }
            }
        }
    }

    let mut list: Vec<TikTokGiftItem> = map.into_values().map(|(_, item)| item).collect();
    list.sort_by(|a, b| {
        a.diamond_count
            .cmp(&b.diamond_count)
            .then_with(|| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()))
    });
    if list.is_empty() {
        return Err("TikTok gift list was empty".to_string());
    }
    Ok(list)
}

pub async fn refresh_catalog(
    client: &reqwest::Client,
    data_dir: &Path,
    room_id: Option<&str>,
) -> Result<GiftCatalog, String> {
    let mut urls = Vec::new();
    if let Some(rid) = room_id.filter(|s| !s.trim().is_empty()) {
        urls.push(format!(
            "https://webcast.tiktok.com/webcast/gift/list/?aid=1988&app_name=tiktok_web&device_platform=web_pc&room_id={rid}&region=ID&app_language=id&webcast_language=id"
        ));
    }
    urls.push(
        "https://webcast.tiktok.com/webcast/gift/list/?aid=1988&app_name=tiktok_web&device_platform=web_pc&region=ID&app_language=id&webcast_language=id".to_string(),
    );
    urls.push(
        "https://webcast.tiktok.com/webcast/gift/list/?aid=1988&app_name=tiktok_web&device_platform=web_pc&region=US&app_language=en&webcast_language=en".to_string(),
    );

    let mut last_err = "Failed to fetch TikTok gifts".to_string();
    for url in urls {
        let res = client
            .get(&url)
            .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/132.0.0.0 Safari/537.36")
            .header("Referer", "https://www.tiktok.com/")
            .timeout(Duration::from_secs(9))
            .send()
            .await;
        match res {
            Ok(resp) if resp.status().is_success() => {
                if let Ok(text) = resp.text().await {
                    match parse_gift_list_json(&text) {
                        Ok(gifts) => {
                            let catalog = GiftCatalog {
                                gifts,
                                source: "live".to_string(),
                                updated_at: Utc::now().to_rfc3339(),
                            };
                            save_catalog(data_dir, &catalog);
                            tracing::info!(
                                "Updated TikTok gift catalog: {} unique gifts saved",
                                catalog.gifts.len()
                            );
                            return Ok(catalog);
                        }
                        Err(e) => last_err = e,
                    }
                }
            }
            Ok(resp) => last_err = format!("HTTP {}", resp.status()),
            Err(e) => last_err = format!("Request failed: {e}"),
        }
    }

    Err(last_err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_deduplicates_gift_list() {
        let raw = r#"{"status_code":0,"data":{"gifts":[
            {"id":1,"name":"Galaxy","diamond_count":1000,"image":{"url_list":["https://cdn/g.webp"]}},
            {"id":2,"name":"Rose","diamond_count":1,"image":{"url_list":["https://cdn/r.webp"]}},
            {"id":3,"name":"Level Ship","diamond_count":21000,"is_displayed_on_panel":false},
            {"id":4,"name":"Level Ship","diamond_count":1500,"is_displayed_on_panel":true}
        ]}}"#;
        let gifts = parse_gift_list_json(raw).unwrap();
        assert_eq!(gifts.len(), 3);
        assert_eq!(gifts[0].name, "Rose");
        assert_eq!(gifts[1].name, "Galaxy");
        assert_eq!(gifts[2].name, "Level Ship");
        assert_eq!(gifts[2].diamond_count, 1500);
    }
}
