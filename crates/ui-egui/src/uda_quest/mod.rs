//! Shared Quest presentation only. No document edits, grading or storage.
pub mod components;
pub mod icons;
pub(crate) mod integration;
pub mod tokens;

/// Owner-supplied logo sheet; use the coloured wordmark region, preserving its aspect ratio.
pub const LOGO: &[u8] = include_bytes!("../../../../docs/uda-quest/design/01_Logo_chinh_thuc.png");

pub fn load_logo(ctx: &egui::Context) -> Result<egui::TextureHandle, image::ImageError> {
    let rgba = image::load_from_memory(LOGO)?.crop_imm(200, 550, 1040, 265).to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Ok(ctx.load_texture("uda-quest-official-logo", egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()), Default::default()))
}

pub fn logo(ui: &mut egui::Ui, texture: &egui::TextureHandle, width: f32) -> egui::Response {
    // The texture contains only the coloured wordmark and slogan.
    ui.add(egui::Image::new(texture).fit_to_exact_size(egui::vec2(width, width * 265.0 / 1040.0)))
        .on_hover_text("UDA Quest — Học thực chất, làm cực chất.")
}

#[cfg(test)]
mod tests;
