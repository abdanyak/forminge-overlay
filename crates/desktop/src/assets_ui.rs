use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use forminge_core::assets::{assets_dir, is_safe_filename};
use forminge_core::mlbb::embedded_mlbb_badge_png;
use std::collections::HashMap;
use std::path::Path;

const APP_LOGO_PNG: &[u8] = include_bytes!("../../../src-tauri/icons/icon.png");
const DEFAULT_AVATAR_IDLE: &[u8] = include_bytes!("../../core/overlays/defaults/avatar-idle.png");
const DEFAULT_AVATAR_TALKING: &[u8] = include_bytes!("../../core/overlays/defaults/avatar-talking.png");

pub struct UiAssets {
    pub logo: Option<TextureHandle>,
    pub mlbb_badges: HashMap<u32, TextureHandle>,
    pub default_avatar_idle: Option<TextureHandle>,
    pub default_avatar_talking: Option<TextureHandle>,
    custom_cache: HashMap<String, Option<TextureHandle>>,
}

impl UiAssets {
    pub fn load(ctx: &Context) -> Self {
        let logo = load_tex_from_bytes(ctx, "flork_logo", APP_LOGO_PNG);
        let default_avatar_idle = load_tex_from_bytes(ctx, "avatar_idle_default", DEFAULT_AVATAR_IDLE);
        let default_avatar_talking = load_tex_from_bytes(ctx, "avatar_talk_default", DEFAULT_AVATAR_TALKING);

        let mut mlbb_badges = HashMap::new();
        for tier_id in [0u32, 1, 3, 4, 5, 6, 7, 8, 9] {
            if let Some(bytes) = embedded_mlbb_badge_png(tier_id) {
                if let Some(tex) = load_tex_from_bytes(ctx, &format!("mlbb_tier_{tier_id}"), bytes) {
                    mlbb_badges.insert(tier_id, tex);
                }
            }
        }

        Self {
            logo,
            mlbb_badges,
            default_avatar_idle,
            default_avatar_talking,
            custom_cache: HashMap::new(),
        }
    }

    pub fn custom_image(
        &mut self,
        ctx: &Context,
        data_dir: &Path,
        filename: &str,
    ) -> Option<&TextureHandle> {
        if !is_safe_filename(filename) {
            return None;
        }
        if !self.custom_cache.contains_key(filename) {
            let path = assets_dir(data_dir).join(filename);
            let tex = std::fs::read(&path)
                .ok()
                .and_then(|bytes| load_tex_from_bytes(ctx, &format!("custom_{filename}"), &bytes));
            self.custom_cache.insert(filename.to_string(), tex);
        }
        self.custom_cache.get(filename).and_then(|o| o.as_ref())
    }

    pub fn mlbb_badge(&self, tier_id: u32) -> Option<&TextureHandle> {
        self.mlbb_badges
            .get(&tier_id)
            .or_else(|| self.mlbb_badges.get(&4))
    }

    pub fn invalidate_custom(&mut self, filename: &str) {
        self.custom_cache.remove(filename);
    }
}

pub fn load_app_icon_rgba() -> Option<(Vec<u8>, u32, u32)> {
    let img = image::load_from_memory(APP_LOGO_PNG).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    Some((img.into_raw(), w, h))
}

fn load_tex_from_bytes(ctx: &Context, name: &str, bytes: &[u8]) -> Option<TextureHandle> {
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture(name, color, TextureOptions::LINEAR))
}
