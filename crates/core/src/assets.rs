use std::f32::consts::TAU;
use std::fs;
use std::path::{Path, PathBuf};

pub const MAX_UPLOAD_BYTES: usize = 15 * 1024 * 1024; // 15 MB

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssetKind {
    Image,
    Sound,
}

pub fn assets_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("assets")
}

pub fn is_safe_filename(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 128
        && !name.contains("..")
        && !name.contains('/')
        && !name.contains('\\')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
}

pub fn mime_for_filename(name: &str) -> &'static str {
    match Path::new(name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("mp3") => "audio/mpeg",
        Some("wav") => "audio/wav",
        Some("ogg") => "audio/ogg",
        Some("m4a") => "audio/mp4",
        _ => "application/octet-stream",
    }
}

pub fn validate_and_save_asset(
    data_dir: &Path,
    kind: AssetKind,
    original_name: &str,
    bytes: &[u8],
) -> Result<String, String> {
    if bytes.is_empty() {
        return Err("File is empty".to_string());
    }
    if bytes.len() > MAX_UPLOAD_BYTES {
        return Err("File exceeds 15 MB limit".to_string());
    }

    let ext = Path::new(original_name)
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .ok_or_else(|| "Missing file extension".to_string())?;

    let allowed = match kind {
        AssetKind::Image => matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "gif" | "webp"),
        AssetKind::Sound => matches!(ext.as_str(), "mp3" | "wav" | "ogg" | "m4a"),
    };
    if !allowed {
        return Err(format!("Unsupported file type: .{ext}"));
    }

    // Minimal magic-byte sanity check so renamed executables/HTML cannot be uploaded
    let valid_magic = match ext.as_str() {
        "png" => bytes.starts_with(b"\x89PNG\r\n\x1a\n"),
        "jpg" | "jpeg" => bytes.starts_with(&[0xFF, 0xD8, 0xFF]),
        "gif" => bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a"),
        "webp" => bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP",
        "wav" => bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE",
        "ogg" => bytes.starts_with(b"OggS"),
        "mp3" => bytes.starts_with(b"ID3") || (bytes.len() >= 2 && bytes[0] == 0xFF && (bytes[1] & 0xE0) == 0xE0),
        "m4a" => bytes.len() >= 12 && &bytes[4..8] == b"ftyp",
        _ => false,
    };
    if !valid_magic {
        return Err(format!("File content does not match .{ext} format"));
    }

    let dir = assets_dir(data_dir);
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create assets dir: {e}"))?;
    let prefix = match kind {
        AssetKind::Image => "img",
        AssetKind::Sound => "snd",
    };
    let filename = format!("{prefix}-{}.{ext}", uuid::Uuid::new_v4());
    fs::write(dir.join(&filename), bytes).map_err(|e| format!("Failed to save asset: {e}"))?;
    Ok(filename)
}

/// Synthesizes clean, pleasant default PCM WAV alert chimes in memory so alerts work
/// out of the box with zero external sound asset licensing issues.
pub fn synthesize_default_sound(event_kind: &str) -> Vec<u8> {
    let sample_rate: u32 = 22_050;
    let notes: &[(f32, f32, f32)] = match event_kind {
        // (frequency_hz, start_sec, duration_sec)
        "follow" => &[(523.25, 0.0, 0.14), (659.25, 0.11, 0.16), (783.99, 0.22, 0.30)],
        "subscribe" => &[
            (523.25, 0.0, 0.12),
            (659.25, 0.10, 0.12),
            (783.99, 0.20, 0.14),
            (1046.50, 0.32, 0.42),
        ],
        "share" => &[(440.0, 0.0, 0.12), (587.33, 0.10, 0.26)],
        "gift" => &[
            (587.33, 0.0, 0.10),
            (783.99, 0.08, 0.12),
            (987.77, 0.16, 0.14),
            (1174.66, 0.26, 0.38),
        ],
        _ => &[(660.0, 0.0, 0.16)], // gentle join ping
    };

    let total_sec = notes
        .iter()
        .map(|(_, s, d)| s + d)
        .fold(0.25f32, f32::max)
        + 0.05;
    let num_samples = (total_sec * sample_rate as f32) as usize;
    let mut pcm = vec![0i16; num_samples];

    for (i, sample) in pcm.iter_mut().enumerate() {
        let t = i as f32 / sample_rate as f32;
        let mut val = 0.0f32;
        for &(freq, start, dur) in notes {
            if t >= start && t <= start + dur {
                let lt = t - start;
                let attack = (lt / 0.012).min(1.0);
                let release = ((dur - lt) / (dur * 0.65)).clamp(0.0, 1.0);
                let env = attack * release * release;
                let wave = (TAU * freq * lt).sin() * 0.72 + (TAU * freq * 2.0 * lt).sin() * 0.18;
                val += wave * env * 0.42;
            }
        }
        *sample = (val.clamp(-0.95, 0.95) * i16::MAX as f32) as i16;
    }

    let data_bytes = (pcm.len() * 2) as u32;
    let mut wav = Vec::with_capacity(44 + data_bytes as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // Mono
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for s in pcm {
        wav.extend_from_slice(&s.to_le_bytes());
    }
    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal() {
        assert!(!is_safe_filename("../secret.png"));
        assert!(!is_safe_filename("a/b.png"));
        assert!(!is_safe_filename(""));
        assert!(is_safe_filename("img-1234.png"));
    }

    #[test]
    fn rejects_fake_png_magic() {
        let dir = tempfile::tempdir().unwrap();
        let res = validate_and_save_asset(dir.path(), AssetKind::Image, "evil.png", b"<script>");
        assert!(res.is_err());
    }

    #[test]
    fn accepts_valid_png_and_generates_wav() {
        let dir = tempfile::tempdir().unwrap();
        let png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR";
        let name = validate_and_save_asset(dir.path(), AssetKind::Image, "avatar.png", png).unwrap();
        assert!(is_safe_filename(&name));
        assert!(name.ends_with(".png"));

        let wav = synthesize_default_sound("gift");
        assert!(wav.starts_with(b"RIFF"));
        assert_eq!(&wav[8..12], b"WAVE");
    }
}
