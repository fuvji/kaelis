//! The Kaelis mark: an aurora crystal with a glowing core.
//!
//! Fourteen flat facets cut one tall crystal shard. The crown is polished ice
//! and sky; the shoulders carry Kaelis blue and aurora teal; a bright mint and
//! ice core glows in the middle; the pavilion cools into violet and deep indigo
//! toward the tip. There is no plate, stroke or shadow: every pixel outside the
//! shard is transparent, so the mark sits on any surface. At 16 px the tones
//! merge into one sharp crystal with a bright heart.
//!
//! The geometry lives in a 128-unit grid so `tools/make-brand-assets.ps1` and
//! the site SVG copy the exact same points.

use eframe::egui;

/// Crown highlight: the left bevel catches the light.
const CROWN_L: egui::Color32 = egui::Color32::from_rgb(232, 242, 255);
/// Second ice tone: the right bevel.
const CROWN_R: egui::Color32 = egui::Color32::from_rgb(194, 215, 255);
/// Table gloss: the polished left table facet.
const TABLE_L: egui::Color32 = egui::Color32::from_rgb(244, 248, 255);
/// Table sky: the right table facet.
const TABLE_R: egui::Color32 = egui::Color32::from_rgb(169, 201, 255);
/// Aurora mint: the left shoulder.
const SHOULDER_L: egui::Color32 = egui::Color32::from_rgb(143, 240, 225);
/// Aurora teal: the main left face.
const MID_L: egui::Color32 = egui::Color32::from_rgb(85, 220, 203);
/// Sky blue: the right shoulder.
const SHOULDER_R: egui::Color32 = egui::Color32::from_rgb(157, 189, 255);
/// Kaelis blue: the main right face.
const MID_R: egui::Color32 = egui::Color32::from_rgb(112, 152, 255);
/// Glowing ice: the right half of the core.
const CORE_R: egui::Color32 = egui::Color32::from_rgb(232, 244, 255);
/// Glowing mint: the left half of the core.
const CORE_L: egui::Color32 = egui::Color32::from_rgb(184, 255, 243);
/// Deep teal: the lower left waist.
const LOWER_L: egui::Color32 = egui::Color32::from_rgb(47, 179, 166);
/// Aurora violet: the lower left pavilion.
const VIOLET: egui::Color32 = egui::Color32::from_rgb(161, 136, 255);
/// Deep blue: the lower right waist.
const DEEP: egui::Color32 = egui::Color32::from_rgb(74, 104, 238);
/// Indigo: the lower right pavilion and tip.
const INDIGO: egui::Color32 = egui::Color32::from_rgb(52, 70, 196);

/// Outline points on the 128-unit design grid, clockwise from the top.
const A: (f32, f32) = (62.0, 4.0);
const B: (f32, f32) = (94.0, 22.0);
const C: (f32, f32) = (106.0, 56.0);
const D: (f32, f32) = (96.0, 88.0);
const E: (f32, f32) = (58.0, 124.0);
const F: (f32, f32) = (26.0, 96.0);
const G: (f32, f32) = (20.0, 58.0);
const H: (f32, f32) = (36.0, 24.0);
/// Crown table corners.
const T1: (f32, f32) = (62.0, 16.0);
const T2: (f32, f32) = (82.0, 30.0);
const T3: (f32, f32) = (58.0, 46.0);
const T4: (f32, f32) = (42.0, 32.0);
/// Inner aurora core corners.
const C1: (f32, f32) = (58.0, 50.0);
const C2: (f32, f32) = (74.0, 68.0);
const C3: (f32, f32) = (56.0, 98.0);
const C4: (f32, f32) = (40.0, 74.0);

/// The fourteen flat facets, each a convex polygon in the 128-unit grid.
const FACETS: [(&[(f32, f32)], egui::Color32); 14] = [
    (&[A, H, T4, T1], CROWN_L),
    (&[A, T1, T2, B], CROWN_R),
    (&[T1, T4, T3], TABLE_L),
    (&[T1, T3, T2], TABLE_R),
    (&[H, G, T4], SHOULDER_L),
    (&[T4, G, C4, C1, T3], MID_L),
    (&[B, C, T2], SHOULDER_R),
    (&[T2, C, C2, C1, T3], MID_R),
    (&[C1, C2, C3], CORE_R),
    (&[C1, C3, C4], CORE_L),
    (&[G, F, C4], LOWER_L),
    (&[C4, F, E, C3], VIOLET),
    (&[C, D, C2], DEEP),
    (&[C2, D, E, C3], INDIGO),
];

/// Whether a grid point falls inside a convex polygon, including its edges.
/// Works for either winding direction and for triangles or quads.
#[cfg(test)]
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
#[cfg(test)]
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
///
/// The 4x grid is filled one facet at a time with horizontal spans, so a
/// 64 px icon costs a few thousand operations instead of a polygon test per
/// sample. The icon is built on the start-up path, before the first frame.
pub(crate) fn icon(size: u32) -> egui::IconData {
    const SUPERSAMPLE: u32 = 4;
    let high = size * SUPERSAMPLE;
    let scale = high as f32 / 128.0;
    // Facet index per 4x sample: 0 is empty, `n + 1` is FACETS[n].
    let mut grid = vec![0_u8; (high * high) as usize];
    for (index, (polygon, _)) in FACETS.iter().enumerate() {
        let points: Vec<(f32, f32)> = polygon
            .iter()
            .map(|(x, y)| (x * scale, y * scale))
            .collect();
        let top = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
        let bottom = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
        let first_row = top.floor().clamp(0.0, high as f32) as u32;
        let last_row = bottom.ceil().clamp(0.0, high as f32) as u32;
        for row in first_row..last_row {
            let y = row as f32 + 0.5;
            let mut crossings = [0.0_f32; 8];
            let mut count = 0_usize;
            for corner in 0..points.len() {
                let (x0, y0) = points[corner];
                let (x1, y1) = points[(corner + 1) % points.len()];
                // Half-open rule: an edge counts on its upper end only, so a
                // scanline through a shared vertex does not double-count it.
                if (y0 <= y) != (y1 <= y) {
                    crossings[count] = x0 + (y - y0) * (x1 - x0) / (y1 - y0);
                    count += 1;
                }
            }
            crossings[..count].sort_by(|a, b| a.total_cmp(b));
            let mut pair = 0_usize;
            while pair + 1 < count {
                // Sample centres are row + 0.5; a centre belongs to the span
                // when it lies between the two crossings.
                let from = ((crossings[pair] - 0.5).ceil()).clamp(0.0, high as f32) as u32;
                let to = ((crossings[pair + 1] - 0.5).ceil()).clamp(0.0, high as f32) as u32;
                for column in from..to {
                    grid[(row * high + column) as usize] = index as u8 + 1;
                }
                pair += 2;
            }
        }
    }
    let samples = (SUPERSAMPLE * SUPERSAMPLE) as f32;
    let mut rgba = vec![0_u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let mut total = 0_u32;
            let mut sums = [0_u64; 3];
            for sy in 0..SUPERSAMPLE {
                for sx in 0..SUPERSAMPLE {
                    let index =
                        grid[((y * SUPERSAMPLE + sy) * high + x * SUPERSAMPLE + sx) as usize];
                    if index == 0 {
                        continue;
                    }
                    let color = FACETS[index as usize - 1].1;
                    total += 1;
                    sums[0] += u64::from(color.r());
                    sums[1] += u64::from(color.g());
                    sums[2] += u64::from(color.b());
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
        // Crown, both faces, the glowing core, and the long base are solid.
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
        // Sample the main blue face, clear of the core and the ridge.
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
