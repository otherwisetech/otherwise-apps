//! The shared building blocks come from otherwise-ui; only the hub's own icons live here.
use gpui::*;
use std::sync::{Arc, LazyLock};

pub use otherwise_ui::{chip, filled_button, glyph, icon, icon_button, outline_button, section_title, segment, segmented};

pub const GRID: &str = "icons/layout-grid.svg";
pub const LIST: &str = "icons/list.svg";
pub const DOWNLOAD: &str = "icons/download.svg";
pub const REFRESH: &str = "icons/refresh.svg";
pub const UPDATE: &str = "icons/arrow-up-circle.svg";
pub const TRASH: &str = "icons/trash.svg";
pub const SORT: &str = "icons/arrow-up-down.svg";

/// Otherwise Technologies' symbol and horizontal lockup, from the brand kit: the colour
/// version on light surfaces, the dark-background one (white tile) on dark. The dark files are
/// the kit's `fondo-oscuro` without its background square, so they sit on any dark surface.
/// Colour SVGs, so `img` (not the tinted `svg`) draws them.
const SYMBOL_LIGHT_SVG: &[u8] = include_bytes!("../assets/brand/otherwise-isotipo-color.svg");
const SYMBOL_DARK_SVG: &[u8] = include_bytes!("../assets/brand/otherwise-isotipo-fondo-oscuro.svg");
const LOCKUP_LIGHT_SVG: &[u8] = include_bytes!("../assets/brand/otherwise-horizontal-color.svg");
const LOCKUP_DARK_SVG: &[u8] = include_bytes!("../assets/brand/otherwise-horizontal-fondo-oscuro.svg");
static SYMBOL_LIGHT: LazyLock<Arc<Image>> = LazyLock::new(|| svg_image(SYMBOL_LIGHT_SVG));
static SYMBOL_DARK: LazyLock<Arc<Image>> = LazyLock::new(|| svg_image(SYMBOL_DARK_SVG));
static LOCKUP_LIGHT: LazyLock<Arc<Image>> = LazyLock::new(|| svg_image(LOCKUP_LIGHT_SVG));
static LOCKUP_DARK: LazyLock<Arc<Image>> = LazyLock::new(|| svg_image(LOCKUP_DARK_SVG));
/// The horizontal lockup's width / height (its viewBox, 624.41 × 140.85).
const LOCKUP_RATIO: f32 = 624.41 / 140.85;

fn svg_image(bytes: &'static [u8]) -> Arc<Image> {
    Arc::new(Image::from_bytes(ImageFormat::Svg, bytes.to_vec()))
}

/// The brand symbol (the "o" on its rounded tile), `size` px square.
pub fn brand_symbol(dark: bool, size: f32) -> Img {
    img(if dark { SYMBOL_DARK.clone() } else { SYMBOL_LIGHT.clone() }).flex_none().size(px(size))
}

/// The horizontal lockup (symbol, "otherwise", "technologies"), `width` px wide.
pub fn brand_lockup(dark: bool, width: f32) -> Img {
    img(if dark { LOCKUP_DARK.clone() } else { LOCKUP_LIGHT.clone() }).flex_none().w(px(width)).h(px(width / LOCKUP_RATIO))
}

#[cfg(test)]
mod tests {
    use super::{LOCKUP_DARK_SVG, LOCKUP_LIGHT_SVG, LOCKUP_RATIO, SYMBOL_DARK_SVG, SYMBOL_LIGHT_SVG};

    fn view_box(svg: &[u8]) -> [f32; 4] {
        let s = std::str::from_utf8(svg).unwrap();
        let v = s.split("viewBox=\"").nth(1).unwrap().split('"').next().unwrap();
        let n: Vec<f32> = v.split_whitespace().map(|x| x.parse().unwrap()).collect();
        [n[0], n[1], n[2], n[3]]
    }

    #[test]
    fn brand_files_match_their_frames() {
        // The dark versions are cropped to the same frame as the colour ones, without the
        // kit's background square.
        for (light, dark) in [(SYMBOL_LIGHT_SVG, SYMBOL_DARK_SVG), (LOCKUP_LIGHT_SVG, LOCKUP_DARK_SVG)] {
            assert_eq!(view_box(light)[2..], view_box(dark)[2..]);
            assert!(!std::str::from_utf8(dark).unwrap().contains("<rect"));
        }
        let [_, _, w, h] = view_box(LOCKUP_LIGHT_SVG);
        assert!((w / h - LOCKUP_RATIO).abs() < 1e-4);
    }
}
