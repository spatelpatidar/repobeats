//! Turns a photo into a grid of colored cells that follows the real image.
//!
//! The photo is cropped to a square (centered, a little towards the top so a
//! face stays in frame) and shrunk to `cells` x `cells` pixels, one per cell.
//! Then two things happen to each cell:
//!
//! - *Subject*: the background color is read from the border of the photo, and
//!   a cell that is close to it fades into the card instead of drawing a bright
//!   slab (a white avatar background would otherwise swamp the card). The
//!   silhouette of the person is what stays.
//! - *Color*: in [`PortraitColor::Theme`] the lightness of the cell, stretched
//!   so the darkest part of the subject is the shadow tone and the brightest the
//!   highlight tone, picks a color from the theme. In
//!   [`PortraitColor::Original`] the cell keeps the real color of the photo.
//!
//! Either way the shading of the cells is the shading of the photo.

use image::{DynamicImage, RgbImage, imageops, imageops::FilterType};

use super::theme::HeroTheme;
use crate::card::Rgb;

/// The mean distance (0 to 1) of the border of a photo from its average color
/// under which the background counts as plain.
const PLAIN_BACKGROUND: f64 = 0.08;

/// How the cells of the portrait are colored.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum PortraitColor {
    /// The lightness of the photo, drawn in the colors of the theme.
    #[default]
    Theme,
    /// The real colors of the photo.
    Original,
}

/// The photo as colored cells, row by row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Portrait {
    /// Cells per side.
    pub cells: usize,
    /// `cells * cells` colors, the top row first.
    pub colors: Vec<Rgb>,
}

/// Why a photo could not be drawn.
#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[error("the profile image could not be read: {0}")]
pub struct PortraitError(String);

fn luma(color: Rgb) -> f64 {
    (0.2126 * f64::from(color.0) + 0.7152 * f64::from(color.1) + 0.0722 * f64::from(color.2))
        / 255.0
}

fn distance(a: Rgb, b: Rgb) -> f64 {
    let channel = |a: u8, b: u8| (f64::from(a) - f64::from(b)).powi(2);
    (channel(a.0, b.0) + channel(a.1, b.1) + channel(a.2, b.2)).sqrt() / 441.672_955_9
}

fn smoothstep(low: f64, high: f64, value: f64) -> f64 {
    let t = ((value - low) / (high - low)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn average(colors: &[Rgb]) -> Rgb {
    if colors.is_empty() {
        return Rgb(0, 0, 0);
    }
    let sum = colors.iter().fold([0u32; 3], |sum, color| {
        [
            sum[0] + u32::from(color.0),
            sum[1] + u32::from(color.1),
            sum[2] + u32::from(color.2),
        ]
    });
    let count = colors.len() as u32;
    Rgb(
        (sum[0] / count) as u8,
        (sum[1] / count) as u8,
        (sum[2] / count) as u8,
    )
}

impl Portrait {
    /// Reads an encoded image (PNG, JPEG, GIF or WebP).
    pub fn from_bytes(
        bytes: &[u8],
        cells: usize,
        mode: PortraitColor,
        theme: &HeroTheme,
    ) -> Result<Self, PortraitError> {
        let image =
            image::load_from_memory(bytes).map_err(|error| PortraitError(error.to_string()))?;
        Ok(Self::from_image(&image, cells, mode, theme))
    }

    pub fn from_image(
        image: &DynamicImage,
        cells: usize,
        mode: PortraitColor,
        theme: &HeroTheme,
    ) -> Self {
        let cells = cells.max(1);
        let base = square(&flatten(image));
        let (background, subject_frame, plain) = find_subject(&base);
        let frame = if plain {
            find_head(&base, background).unwrap_or(subject_frame)
        } else {
            subject_frame
        };
        let cropped = imageops::crop_imm(&base, frame.0, frame.1, frame.2, frame.2).to_image();
        // Sharpen first, so the edges of the face survive the shrinking.
        let sharp = imageops::unsharpen(&cropped, 1.2, 2);
        let small = imageops::resize(&sharp, cells as u32, cells as u32, FilterType::Lanczos3);
        let samples: Vec<Rgb> = small
            .pixels()
            .map(|pixel| Rgb(pixel[0], pixel[1], pixel[2]))
            .collect();

        // With a plain background the cells that look like it fade into the
        // card. A photo that fills the frame has no background to remove.
        let subject: Vec<f64> = samples
            .iter()
            .map(|color| {
                if plain {
                    smoothstep(0.05, 0.22, distance(*color, background))
                } else {
                    1.0
                }
            })
            .collect();

        // Stretch the lightness of the subject so the face uses the whole
        // range between shadow and highlight, whatever the photo's exposure.
        let mut lights: Vec<f64> = samples
            .iter()
            .zip(&subject)
            .filter(|(_, strength)| **strength > 0.5)
            .map(|(color, _)| luma(*color))
            .collect();
        lights.sort_by(f64::total_cmp);
        let (low, high) = match lights.len() {
            0 => (0.0, 1.0),
            count => (
                lights[count * 3 / 100],
                lights[(count * 97 / 100).min(count - 1)],
            ),
        };
        let span = (high - low).max(0.05);
        let rank = |light: f64| {
            if lights.is_empty() {
                return 0.5;
            }
            let below = lights.partition_point(|value| *value < light);
            let upto = lights.partition_point(|value| *value <= light);
            (below + upto) as f64 / 2.0 / lights.len() as f64
        };

        let colors = samples
            .iter()
            .zip(&subject)
            .map(|(color, strength)| {
                let cell = match mode {
                    PortraitColor::Theme => {
                        let light = luma(*color);
                        // Half the stretched lightness, half its rank among
                        // the cells: the rank spreads the tones evenly, so a
                        // photo keeps the detail of its face.
                        let tone = 0.5 * contrast((light - low) / span) + 0.5 * rank(light);
                        // Seven flat shades, from shadow to highlight.
                        theme.tone(((tone * 7.0) as usize).min(6) as f64 / 6.0)
                    }
                    PortraitColor::Original => *color,
                };
                // A cell is a whole square or an empty one, never a blend.
                if *strength > 0.5 { cell } else { theme.dot_off }
            })
            .collect();
        Self { cells, colors }
    }
}

/// On a plain background, the square around the head: from the top of the
/// subject down to the neck, where the outline narrows before the shoulders.
/// `None` when the outline has no neck.
fn find_head(base: &RgbImage, background: Rgb) -> Option<(u32, u32, u32)> {
    const GRID: u32 = 96;
    let thumb = imageops::resize(base, GRID, GRID, FilterType::Triangle);
    let rows: Vec<Option<(u32, u32)>> = (0..GRID)
        .map(|y| {
            let mut filled = (0..GRID).filter(|x| {
                let p = thumb.get_pixel(*x, y);
                distance(Rgb(p[0], p[1], p[2]), background) > 0.14
            });
            let left = filled.next()?;
            Some((left, filled.next_back().unwrap_or(left)))
        })
        .collect();
    let top = rows.iter().position(Option::is_some)?;
    let (mut widest, mut span) = (0, (0, 0));
    for (y, row) in rows.iter().enumerate().skip(top) {
        let (left, right) = (*row)?;
        let width = right - left + 1;
        if width > widest {
            (widest, span) = (width, (left, right));
        } else if width * 4 < widest * 3 && y - top > widest as usize / 2 {
            // Go on to the narrowest row, so the chin stays in.
            let mut neck = y;
            let span_of = |row: usize| rows.get(row).copied().flatten().map(|(l, r)| r - l);
            while matches!((span_of(neck), span_of(neck + 1)), (Some(here), Some(next)) if next <= here)
            {
                neck += 1;
            }
            let extent = f64::from(widest.max((neck - top) as u32)) * 1.1;
            let extent = extent.clamp(f64::from(GRID) * 0.2, f64::from(GRID));
            let clamp = |start: f64| start.clamp(0.0, f64::from(GRID) - extent);
            let x = clamp(f64::from(span.0 + span.1 + 1) / 2.0 - extent / 2.0);
            let y = clamp(top as f64 - extent * 0.05);
            let scale = f64::from(base.width()) / f64::from(GRID);
            return Some((
                (x * scale) as u32,
                (y * scale) as u32,
                ((extent * scale) as u32).max(1),
            ));
        }
    }
    None
}

/// An S-curve: darker darks and brighter lights, so the face has depth.
fn contrast(light: f64) -> f64 {
    // The gamma lifts the dark half, so dark hair keeps its texture.
    let x = light.clamp(0.0, 1.0).powf(0.72);
    0.35 * x + 0.65 * (x * x * (3.0 - 2.0 * x))
}

/// The image on a white background (a transparent avatar has no black halo).
fn flatten(image: &DynamicImage) -> RgbImage {
    let rgba = image.to_rgba8();
    RgbImage::from_fn(rgba.width(), rgba.height(), |x, y| {
        let pixel = rgba.get_pixel(x, y);
        let alpha = f64::from(pixel[3]) / 255.0;
        let blend = |value: u8| (f64::from(value) * alpha + 255.0 * (1.0 - alpha)).round() as u8;
        image::Rgb([blend(pixel[0]), blend(pixel[1]), blend(pixel[2])])
    })
}

/// The largest centered square, a little towards the top where a face is.
fn square(image: &RgbImage) -> RgbImage {
    let (width, height) = image.dimensions();
    let side = width.min(height).max(1);
    imageops::crop_imm(image, (width - side) / 2, (height - side) / 4, side, side).to_image()
}

/// The background color of the photo, and the square `(left, top, side)` that
/// frames the subject: the box of everything that differs from the background,
/// with a margin. A face that is small in the photo fills the card this way.
fn find_subject(base: &RgbImage) -> (Rgb, (u32, u32, u32), bool) {
    const GRID: u32 = 96;
    let side = base.width();
    let thumb = imageops::resize(base, GRID, GRID, FilterType::Triangle);
    let at = |x: u32, y: u32| {
        let pixel = thumb.get_pixel(x, y);
        Rgb(pixel[0], pixel[1], pixel[2])
    };
    // The bottom edge is left out: shoulders usually run off it.
    let border: Vec<Rgb> = (0..GRID)
        .map(|x| at(x, 0))
        .chain((0..GRID * 2 / 3).flat_map(|y| [at(0, y), at(GRID - 1, y)]))
        .collect();
    let background = average(&border);
    // A plain background is one color all around the photo. Anything else (a
    // room, a street, a sky) is part of the picture, so it is kept whole.
    let spread = border
        .iter()
        .map(|color| distance(*color, background))
        .sum::<f64>()
        / border.len() as f64;
    if spread > PLAIN_BACKGROUND {
        return (background, (0, 0, side), false);
    }

    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for y in 0..GRID {
        for x in 0..GRID {
            if distance(at(x, y), background) > 0.14 {
                xs.push(x);
                ys.push(y);
            }
        }
    }
    let whole = (background, (0, 0, side), true);
    if xs.len() < (GRID * GRID / 200) as usize {
        return whole;
    }
    xs.sort_unstable();
    ys.sort_unstable();
    // Ignore the odd stray cell at the edges of the box.
    let trim = xs.len() / 100;
    let (left, right) = (xs[trim], xs[xs.len() - 1 - trim]);
    let (top, bottom) = (ys[trim], ys[ys.len() - 1 - trim]);
    let center_x = f64::from(left + right + 1) / 2.0;
    let center_y = f64::from(top + bottom + 1) / 2.0;
    let extent = f64::from((right - left + 1).max(bottom - top + 1)) * 1.08;
    let extent = extent.clamp(f64::from(GRID) * 0.4, f64::from(GRID));
    let corner = |center: f64| (center - extent / 2.0).clamp(0.0, f64::from(GRID) - extent);
    let scale = f64::from(side) / f64::from(GRID);
    let frame = (
        (corner(center_x) * scale) as u32,
        (corner(center_y) * scale) as u32,
        ((extent * scale) as u32).clamp(1, side),
    );
    (
        background,
        (
            frame.0.min(side - 1),
            frame.1.min(side - 1),
            frame
                .2
                .min(side - frame.0.min(side - 1))
                .min(side - frame.1.min(side - 1))
                .max(1),
        ),
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb as Pixel, RgbImage};

    /// A dark disc with a bright spot on a white background.
    fn disc() -> DynamicImage {
        let mut image = RgbImage::from_pixel(64, 64, Pixel([255, 255, 255]));
        for y in 0..64u32 {
            for x in 0..64u32 {
                let (dx, dy) = (f64::from(x) - 32.0, f64::from(y) - 32.0);
                if dx * dx + dy * dy < 20.0 * 20.0 {
                    let spot = (dx + 8.0).powi(2) + (dy + 8.0).powi(2) < 36.0;
                    image.put_pixel(
                        x,
                        y,
                        Pixel(if spot { [230, 170, 120] } else { [90, 40, 30] }),
                    );
                }
            }
        }
        DynamicImage::ImageRgb8(image)
    }

    #[test]
    fn the_background_fades_and_the_subject_stays() {
        let theme = HeroTheme::default_theme();
        let portrait = Portrait::from_image(&disc(), 16, PortraitColor::Theme, theme);
        assert_eq!(portrait.colors.len(), 256);
        // The corner is the white background: it becomes the "off" color.
        assert_eq!(portrait.colors[0], theme.dot_off);
        // The middle is the subject: it is not.
        assert_ne!(portrait.colors[8 * 16 + 8], theme.dot_off);
    }

    #[test]
    fn the_shading_follows_the_photo() {
        let theme = HeroTheme::default_theme();
        let portrait = Portrait::from_image(&disc(), 32, PortraitColor::Theme, theme);
        let at = |row: usize, column: usize| portrait.colors[row * 32 + column];
        // The bright spot (up and left of the center) is lighter than the rim.
        let spot = at(10, 10);
        let rim = at(16, 26);
        assert!(spot.luminance() > rim.luminance(), "{spot:?} vs {rim:?}");
    }

    #[test]
    fn the_original_mode_keeps_the_photo_colors() {
        let theme = HeroTheme::default_theme();
        let portrait = Portrait::from_image(&disc(), 32, PortraitColor::Original, theme);
        // The spot is orange in the photo: red above blue.
        let spot = portrait.colors[10 * 32 + 10];
        assert!(spot.0 > spot.2, "{spot:?}");
        // In theme mode the same cell is a tone of the (red) theme instead.
        let toned =
            Portrait::from_image(&disc(), 32, PortraitColor::Theme, theme).colors[10 * 32 + 10];
        assert!(toned.0 > toned.1 && toned.0 > toned.2);
    }

    #[test]
    fn a_small_subject_fills_the_frame() {
        // A disc of radius 25 in a 128 px photo: without the crop it would be
        // 12% of the cells.
        let mut image = RgbImage::from_pixel(128, 128, Pixel([255, 255, 255]));
        for y in 0..128u32 {
            for x in 0..128u32 {
                let (dx, dy) = (f64::from(x) - 64.0, f64::from(y) - 64.0);
                if dx * dx + dy * dy < 625.0 {
                    image.put_pixel(x, y, Pixel([60, 30, 20]));
                }
            }
        }
        let theme = HeroTheme::default_theme();
        let portrait = Portrait::from_image(
            &DynamicImage::ImageRgb8(image),
            16,
            PortraitColor::Theme,
            theme,
        );
        let filled = portrait
            .colors
            .iter()
            .filter(|color| **color != theme.dot_off)
            .count();
        assert!(filled * 2 > portrait.colors.len(), "{filled} of 256");
    }

    /// A photo that fills the frame: a dark-to-light gradient with a face-like
    /// blob, so its border is not one color.
    fn full_frame_photo() -> DynamicImage {
        let image = RgbImage::from_fn(128, 128, |x, y| {
            let (dx, dy) = (f64::from(x) - 64.0, f64::from(y) - 64.0);
            let ground = (f64::from(x) * 1.6 + 20.0).min(255.0) as u8;
            if dx * dx + dy * dy < 30.0 * 30.0 {
                Pixel([200, 140, 110])
            } else {
                Pixel([ground, ground, ground])
            }
        });
        DynamicImage::ImageRgb8(image)
    }

    #[test]
    fn a_photo_with_a_busy_background_is_kept_whole() {
        let theme = HeroTheme::default_theme();
        let portrait = Portrait::from_image(&full_frame_photo(), 24, PortraitColor::Theme, theme);
        // Nothing is faded away: no border color is mistaken for a background.
        assert!(
            portrait.colors.iter().all(|color| *color != theme.dot_off),
            "a cell of the photo was removed"
        );
    }

    #[test]
    fn the_tones_of_a_photo_are_spread_out() {
        let theme = HeroTheme::default_theme();
        let portrait = Portrait::from_image(&full_frame_photo(), 24, PortraitColor::Theme, theme);
        let mut lights: Vec<f64> = portrait.colors.iter().map(|c| c.luminance()).collect();
        lights.sort_by(f64::total_cmp);
        let (low, high) = (lights[lights.len() / 10], lights[lights.len() * 9 / 10]);
        // Both the shadow and the highlight tones are in use.
        assert!(high - low > 0.25, "{low} {high}");
    }

    #[test]
    fn a_wide_photo_is_cropped_to_a_square() {
        let wide = DynamicImage::ImageRgb8(RgbImage::from_pixel(200, 50, Pixel([10, 10, 10])));
        let portrait =
            Portrait::from_image(&wide, 8, PortraitColor::Theme, HeroTheme::default_theme());
        assert_eq!(portrait.colors.len(), 64);
    }

    #[test]
    fn bytes_that_are_not_an_image_are_an_error() {
        let error = Portrait::from_bytes(
            b"not an image",
            8,
            PortraitColor::Theme,
            HeroTheme::default_theme(),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("profile image"), "{error}");
    }
}
