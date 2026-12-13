//! Optional desktop presentation overrides. No lesson rules or document state.
use std::sync::OnceLock;

#[derive(serde::Deserialize, Default)]
#[serde(default)]
pub(super) struct Theme {
    pub colors: std::collections::BTreeMap<String, [u8; 3]>,
    pub sizes: std::collections::BTreeMap<String, f32>,
}

pub(super) fn resource_dir() -> Option<std::path::PathBuf> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let exe = std::env::current_exe().ok()?;
        Some(exe.parent()?.join("resources"))
    }
    #[cfg(target_arch = "wasm32")]
    { None }
}

fn theme() -> &'static Theme {
    static THEME: OnceLock<Theme> = OnceLock::new();
    THEME.get_or_init(|| {
        let Some(dir) = resource_dir() else { return Theme::default() };
        let path = dir.join("theme.json");
        // Cap resource size; malformed or missing overrides retain built-in defaults.
        let Ok(meta) = std::fs::metadata(&path) else { return Theme::default() };
        if meta.len() > 64 * 1024 { return Theme::default(); }
        let Ok(bytes) = std::fs::read(path) else { return Theme::default() };
        serde_json::from_slice(&bytes).unwrap_or_default()
    })
}

pub(super) fn color(key: &str, fallback: egui::Color32) -> egui::Color32 {
    theme().colors.get(key).map_or(fallback, |v| egui::Color32::from_rgb(v[0], v[1], v[2]))
}

pub(super) fn size(key: &str, fallback: f32, min: f32, max: f32) -> f32 {
    theme().sizes.get(key).copied().filter(|v| v.is_finite() && *v >= min && *v <= max).unwrap_or(fallback)
}
