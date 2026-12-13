//! Shared Quest presentation only. No document edits, grading or storage.
pub mod components;
pub mod icons;
pub(crate) mod integration;
pub mod tokens;

/// Owner-supplied logo sheet; use the coloured wordmark region, preserving its aspect ratio.
pub const LOGO: &[u8] = include_bytes!("../../../../docs/uda-quest/design/01_Logo_chinh_thuc.png");

pub fn load_logo(ctx: &egui::Context) -> Result<egui::TextureHandle, image::ImageError> {
    let rgba = image::load_from_memory(LOGO)?.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Ok(ctx.load_texture("uda-quest-official-logo", egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()), Default::default()))
}

pub fn logo(ui: &mut egui::Ui, texture: &egui::TextureHandle, width: f32) -> egui::Response {
    // Pixel bounds in the supplied 1448 × 1086 sheet, including the slogan.
    let uv = egui::Rect::from_min_max(egui::pos2(200.0 / 1448.0, 550.0 / 1086.0), egui::pos2(1240.0 / 1448.0, 815.0 / 1086.0));
    ui.add(egui::Image::new(texture).uv(uv).fit_to_exact_size(egui::vec2(width, width * 265.0 / 1040.0)))
        .on_hover_text("UDA Quest — Học thực chất, làm cực chất.")
}

#[cfg(test)]
mod tests;
