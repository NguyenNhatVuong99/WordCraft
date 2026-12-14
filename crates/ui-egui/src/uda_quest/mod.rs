//! Shared Quest presentation only. No document edits, grading or storage.
pub mod components;
pub mod icons;
pub(crate) mod integration;
pub mod tokens;
mod runtime;
mod roadmap;
mod learning;
mod results;

/// Owner-supplied logo sheet; use the coloured wordmark region, preserving its aspect ratio.
pub const LOGO: &[u8] = include_bytes!("../../../../docs/uda-quest/design/01_Logo_chinh_thuc.png");

pub fn load_logo(ctx: &egui::Context) -> Result<egui::TextureHandle, image::ImageError> {
    let external = runtime::resource_dir().and_then(|dir| {
        let path = dir.join("logo.png");
        if std::fs::metadata(&path).ok()?.len() > 8 * 1024 * 1024 { return None; }
        let image = image::open(path).ok()?;
        (image.width() <= 4096 && image.height() <= 4096 && image.width() > 0 && image.height() > 0)
            .then(|| image.to_rgba8())
    });
    let rgba = match external {
        Some(image) => image,
        None => image::load_from_memory(LOGO)?.crop_imm(200, 550, 1040, 265).to_rgba8(),
    };
    let size = [rgba.width() as usize, rgba.height() as usize];
    Ok(ctx.load_texture("uda-quest-official-logo", egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()), Default::default()))
}

pub fn logo(ui: &mut egui::Ui, texture: &egui::TextureHandle, width: f32) -> egui::Response {
    // The texture contains only the coloured wordmark and slogan.
    let scale = (width / texture.size()[0] as f32).min(60.0 / texture.size()[1] as f32);
    ui.add(egui::Image::new(texture).fit_to_exact_size(egui::vec2(texture.size()[0] as f32 * scale, texture.size()[1] as f32 * scale)))
        .on_hover_text("UDA Quest — Học thực chất, làm cực chất.")
}

#[cfg(test)]
mod tests;
