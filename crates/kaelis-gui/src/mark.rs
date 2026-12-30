//! The Kaelis mark: an aurora crystal shard.
//!
//! One tall faceted crystal with a single ridge that runs from the top point to
//! the bottom tip. Six flat facets wrap the ridge: ice at the crown, Kaelis blue
//! on the right face, aurora teal on the left face, deep blue and violet at the
//! base. There is no plate, stroke or shadow; every pixel outside the shard is
//! transparent, so the mark sits on any surface. At 16 px the facets merge into
//! one sharp, unmistakable crystal silhouette.
//!
//! The geometry lives in a 128-unit grid so `tools/make-brand-assets.ps1` and
//! the site SVG can copy the exact same points.

use eframe::egui;

/// Crown highlight: the top-right facet catches the light.
const ICE_LIGHT: egui::Color32 = egui::Color32::from_rgb(196, 228, 255);
/// Second ice tone: the top-left facet.
const ICE: egui::Color32 = egui::Color32::from_rgb(140, 196, 255);
/// Kaelis blue: the main right face.
const BLUE: egui::Color32 = egui::Color32::from_rgb(104, 160, 255);
/// Aurora teal: the main left face.
const TEAL: egui::Color32 = egui::Color32::from_rgb(95, 224, 207);
/// Deep blue: the lower right facet.
const DEEP: egui::Color32 = egui::Color32::from_rgb(58, 108, 236);
/// Aurora violet: the lower left facet.
const VIOLET: egui::Color32 = egui::Color32::from_rgb(166, 140, 250);

/// Outline and ridge points on the 128-unit design grid.
/// Crown, right shoulder, right waist, bottom tip, left waist, left shoulder,
/// then the two ridge points that split the faces.
const CROWN: (f32, f32) = (64.0, 4.0);
const RIGHT: (f32, f32) = (100.0, 32.0);
const RIGHT_LOW: (f32, f32) = (106.0, 72.0);
const TIP: (f32, f32) = (54.0, 124.0);
const LEFT_LOW: (f32, f32) = (22.0, 88.0);
const LEFT: (f32, f32) = (30.0, 42.0);
const RIDGE_HIGH: (f32, f32) = (66.0, 46.0);
const RIDGE_LOW: (f32, f32) = (58.0, 88.0);

/// The six flat facets, each a convex polygon in the 128-unit grid.
const FACETS: [(&[(f32, f32)], egui::Color32); 6] = [
    (&[CROWN, RIGHT, RIDGE_HIGH], ICE_LIGHT),
    (&[CROWN, RIDGE_HIGH, LEFT], ICE),
    (&[RIGHT, RIGHT_LOW, RIDGE_LOW, RIDGE_HIGH], BLUE),
    (&[LEFT, RIDGE_HIGH, RIDGE_LOW, LEFT_LOW], TEAL),
    (&[RIGHT_LOW, TIP, RIDGE_LOW], DEEP),
    (&[LEFT_LOW, RIDGE_LOW, TIP], VIOLET),
];

/// Whether a grid point falls inside a convex polygon, including its edges.
/// Works for either winding direction and for triangles or quads.
fn inside_polygon(point: (f32, f32), polygon: &[(f32, f32)]) -> bool {
    let mut positive = false;
    let mut negative = false;
    for index in 0..polygon.len() {
        let from = polygon[index];
        let to = polygon[(index + 1) % polygon.len()];
        let cross = (to.0 - from.0) * (point.1 - from.1) - (to.1 - from.1) * (point.0 - from.0);
        if cross > 0.0 {
            positive = true;
        } else if cross < 0.0 {
            negative = true;
        }
        if positive && negative {
            return false;
        }
    }
    true
}

/// Colour of the facet under a unit-square point, if any.
fn facet_at(point: egui::Pos2) -> Option<egui::Color32> {
    let grid = (point.x * 128.0, point.y * 128.0);
    FACETS
        .iter()
        .find(|(polygon, _)| inside_polygon(grid, polygon))
        .map(|(_, color)| *color)
}

/// Glyph coverage for the geometry tests.
#[cfg(test)]
fn inside_glyph(point: egui::Pos2) -> bool {
    facet_at(point).is_some()
}

/// Paint the crystal into `rect`. The background stays transparent: only the
/// flat facets are drawn, each in its own shade.
pub(crate) fn paint(painter: &egui::Painter, rect: egui::Rect) {
    const SCALE: f32 = 1.0 / 128.0;
    for (polygon, color) in FACETS {
        let points = polygon
            .iter()
            .map(|(x, y)| {
                rect.min + egui::vec2(x * SCALE * rect.width(), y * SCALE * rect.height())
            })
            .collect();
        painter.add(egui::Shape::convex_polygon(
            points,
            color,
            egui::Stroke::NONE,
        ));
    }
}

/// Rasterise the mark for the window and tray icons. Rendered at 4x and box
/// filtered, so the crystal is anti-aliased without an image decoder. Every
/// pixel outside the shard keeps `alpha = 0`.
pub(crate) fn icon(size: u32) -> egui::IconData {
    const SUPERSAMPLE: u32 = 4;
    let high = size * SUPERSAMPLE;
    let samples = (SUPERSAMPLE * SUPERSAMPLE) as f32;
    let mut rgba = vec![0_u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let mut total = 0_u32;
            let mut sums = [0_u64; 3];
            for sy in 0..SUPERSAMPLE {
                for sx in 0..SUPERSAMPLE {
                    let px = (x * SUPERSAMPLE + sx) as f32 + 0.5;
                    let py = (y * SUPERSAMPLE + sy) as f32 + 0.5;
                    let point = egui::pos2(px / high as f32, py / high as f32);
                    if let Some(color) = facet_at(point) {
                        total += 1;
                        sums[0] += u64::from(color.r());
                        sums[1] += u64::from(color.g());
                        sums[2] += u64::from(color.b());
                    }
                }
            }
            if total == 0 {
                continue;
            }
            let index = ((y * size + x) * 4) as usize;
            // Each covered sample contributes its facet's colour, so facet
            // edges stay a soft transition instead of a grey fringe.
            for channel in 0..3 {
                rgba[index + channel] = (sums[channel] as f32 / total as f32).round() as u8;
            }
            let cover = total as f32 / samples;
            rgba[index + 3] = (255.0 * cover).round() as u8;
        }
    }
    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}

/// The aurora crystal with no plate: the mark used by the app, the tray, and
/// the site.
pub(crate) fn primary_icon(size: u32) -> egui::IconData {
    icon(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn facets_stay_inside_the_canvas_and_clear_of_its_edges() {
        for (polygon, _) in FACETS {
            for (x, y) in polygon {
                assert!(*x > 8.0 && *x < 120.0, "x {x} too close to the edge");
                assert!(*y > 2.0 && *y < 126.0, "y {y} too close to the edge");
            }
        }
    }

    #[test]
    fn every_facet_is_convex() {
        // A convex polygon turns the same way at every corner, so the raster
        // fill and the egui convex-polygon painter agree on what is inside.
        for (polygon, _) in FACETS {
            let mut sign = 0.0_f32;
            for index in 0..polygon.len() {
                let a = polygon[index];
                let b = polygon[(index + 1) % polygon.len()];
                let c = polygon[(index + 2) % polygon.len()];
                let cross = (b.0 - a.0) * (c.1 - b.1) - (b.1 - a.1) * (c.0 - b.0);
                assert!(cross != 0.0, "collinear facet corner");
                if sign == 0.0 {
                    sign = cross;
                } else {
                    assert!(
                        (cross > 0.0) == (sign > 0.0),
                        "facet is not convex at {a:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn mark_reads_as_one_crystal_shard_at_every_size() {
        // Crown, both faces, and the long base are all solid.
        assert!(inside_glyph(egui::pos2(0.50, 0.20)));
        assert!(inside_glyph(egui::pos2(0.62, 0.42)));
        assert!(inside_glyph(egui::pos2(0.40, 0.55)));
        assert!(inside_glyph(egui::pos2(0.55, 0.78)));
        assert!(inside_glyph(egui::pos2(0.50, 0.70)));
        // The corners and the space beside both waists stay clear: no plate.
        assert!(!inside_glyph(egui::pos2(0.08, 0.08)));
        assert!(!inside_glyph(egui::pos2(0.92, 0.10)));
        assert!(!inside_glyph(egui::pos2(0.95, 0.90)));
        assert!(!inside_glyph(egui::pos2(0.08, 0.72)));
        assert!(!inside_glyph(egui::pos2(0.12, 0.50)));
        assert!(!inside_glyph(egui::pos2(0.80, 0.62)));
    }

    #[test]
    fn rasterised_icon_is_square_with_a_transparent_background() {
        let icon = primary_icon(64);
        assert_eq!(icon.rgba.len(), 64 * 64 * 4);
        assert_eq!((icon.width, icon.height), (64, 64));
        assert_eq!(icon.rgba[3], 0, "top-left corner must be transparent");
        // The plate is gone: the margin outside the shard stays empty.
        let margin = ((32 * 64 + 2) * 4) as usize;
        assert_eq!(icon.rgba[margin + 3], 0, "no background plate");
        // Sample the main blue face, clear of the ridge.
        let face = ((26 * 64 + 32) * 4) as usize;
        assert_eq!(icon.rgba[face + 3], 255);
        assert!(
            icon.rgba[face + 2] > icon.rgba[face],
            "the crystal is blue, not black"
        );
    }

    #[test]
    fn sixteen_pixel_icon_keeps_the_glyph_and_a_clear_background() {
        let icon = primary_icon(16);
        let (mut solid, mut clear, mut dark) = (0_u32, 0_u32, 0_u32);
        for pixel in icon.rgba.as_chunks::<4>().0 {
            if pixel[3] == 0 {
                clear += 1;
            } else if pixel[3] > 128 {
                solid += 1;
                if u32::from(pixel[0]) + u32::from(pixel[1]) + u32::from(pixel[2]) < 180 {
                    dark += 1;
                }
            }
        }
        assert!(solid > 40, "16 px icon lost the glyph: {solid} pixels");
        assert!(
            clear > 80,
            "16 px icon lost its transparency: {clear} pixels"
        );
        assert_eq!(dark, 0, "the glyph stays in the aurora palette");
    }
}
