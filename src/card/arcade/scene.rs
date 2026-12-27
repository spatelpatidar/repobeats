//! Grid model, projections and SVG helpers shared by every game.
//! Games think in (col, row) coordinates. Both projections are affine, so
//! straight lines in the grid stay straight on screen.
use super::options::{ArcadeOptions, ArcadeView};
use super::theme::ArcadeTheme;
use crate::{card::CardOptions, model::ContributionCalendar};
use chrono::Datelike;
use std::fmt::Write;

pub const ROWS: usize = 7;
const PITCH: f64 = 21.0;
const SIZE: f64 = 17.0;
const HW: f64 = 17.0; // iso half width of one grid step
const HH: f64 = 9.8; // iso half height of one grid step
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

#[derive(Clone)]
pub struct Cell {
    pub col: usize,
    pub row: usize,
    pub level: usize,
    pub count: u32,
    pub date: String,
}

pub struct Scene {
    pub view: ArcadeView,
    pub cells: Vec<Cell>,
    pub cols: usize,
    pub total: u64,
    pub width: f64,
    pub height: f64,
    /// Width of the SVG on the page, set by `size`.
    shown_width: f64,
    theme: &'static ArcadeTheme,
    hide_border: bool,
    login: String,
}

impl Scene {
    pub fn new(
        calendar: &ContributionCalendar,
        card: CardOptions,
        options: &ArcadeOptions,
    ) -> Self {
        // one year of days, so at most 54 weeks
        let days = &calendar.days[calendar.days.len().saturating_sub(371)..];
        let mut sorted: Vec<u32> = days.iter().map(|d| d.1).filter(|&c| c > 0).collect();
        sorted.sort_unstable();
        // quantile thresholds, so one huge day does not flatten everything else
        let q = |p: usize| sorted.get(sorted.len() * p / 100).copied().unwrap_or(0);
        let cuts = [q(35), q(60), q(80), q(93)];
        let busiest = sorted.last().copied().unwrap_or(0);
        // weeks start on Sunday, like the profile calendar
        let start = days
            .first()
            .map(|d| d.0 - chrono::Duration::days(i64::from(d.0.weekday().num_days_from_sunday())));
        let cells: Vec<Cell> = days
            .iter()
            .map(|&(date, count)| {
                let at = start.map_or(0, |start| (date - start).num_days().max(0) as usize);
                let level = if count == 0 {
                    0
                } else {
                    let by_share = (1 + cuts.iter().filter(|&&cut| count > cut).count())
                        .min(options.theme.level_count());
                    // the busiest days are the darkest, also when a busy year
                    // has the same big number day after day
                    if count >= busiest {
                        by_share.max(options.theme.level_count().min(count as usize))
                    } else {
                        by_share
                    }
                };
                Cell {
                    col: (at / 7).min(53),
                    row: at % 7,
                    level,
                    count,
                    date: date.format("%Y-%m-%d").to_string(),
                }
            })
            .collect();
        let cols = cells.last().map_or(1, |c| c.col + 1);
        let view = options.view;
        // room below the grid for the brick-breaker paddle and above it for the crane
        let (width, height) = match view {
            ArcadeView::Flat => (160.0 + cols as f64 * PITCH, 500.0),
            ArcadeView::Iso => (
                120.0 + (cols as f64 + 13.0) * HW,
                280.0 + (cols as f64 + 12.0) * HH,
            ),
        };
        Scene {
            view,
            total: days.iter().map(|d| u64::from(d.1)).sum(),
            cells,
            cols,
            width,
            height,
            shown_width: f64::from(card.size.dimensions().0),
            theme: options.theme,
            hide_border: options.hide_border,
            login: calendar.login.clone(),
        }
    }

    /// Width of the SVG on the page.
    pub(super) fn shown_width(&self) -> f64 {
        self.shown_width
    }

    /// Screen position of the centre of a grid slot, on the ground.
    pub fn pos(&self, col: f64, row: f64) -> (f64, f64) {
        match self.view {
            ArcadeView::Flat => (90.0 + col * PITCH, 160.0 + row * PITCH),
            ArcadeView::Iso => (60.0 + (col - row + 12.0) * HW, 200.0 + (col + row) * HH),
        }
    }

    pub fn block_height(&self, level: usize) -> f64 {
        match (self.view, level) {
            (ArcadeView::Flat, _) => 0.0,
            (_, 0) => 3.0,
            (_, l) => 8.0 + l as f64 * 9.0,
        }
    }

    /// One cell shape centred on (0,0): a square, or an isometric prism.
    pub fn shape(&self, class: &str, level: usize, scale: f64) -> String {
        self.shape_z(class, self.block_height(level), scale)
    }

    /// Like `shape`, but with the height given in pixels (a single slab).
    pub fn shape_z(&self, class: &str, z: f64, scale: f64) -> String {
        if self.view == ArcadeView::Flat {
            let s = SIZE * scale;
            return format!(
                r#"<rect class="{class}" x="{:.1}" y="{:.1}" width="{s:.1}" height="{s:.1}" rx="3"/>"#,
                -s / 2.0,
                -s / 2.0
            );
        }
        let (w, h) = (HW * 0.86 * scale, HH * 0.86 * scale);
        let top = format!(
            "0,{:.1} {w:.1},{:.1} 0,{:.1} {:.1},{:.1}",
            -h - z,
            -z,
            h - z,
            -w,
            -z
        );
        let left = format!("{:.1},{:.1} 0,{:.1} 0,{h:.1} {:.1},0", -w, -z, h - z, -w);
        let right = format!("0,{:.1} {w:.1},{:.1} {w:.1},0 0,{h:.1}", h - z, -z);
        format!(
            r##"<polygon class="{class}" points="{left}"/><polygon fill="#000" opacity=".28" points="{left}"/><polygon class="{class}" points="{right}"/><polygon fill="#000" opacity=".45" points="{right}"/><polygon class="{class}" points="{top}"/>"##
        )
    }

    /// Back-to-front order, needed for the 3D view.
    pub fn draw_order(&self) -> Vec<usize> {
        let mut ids: Vec<usize> = (0..self.cells.len()).collect();
        ids.sort_by_key(|&i| (self.cells[i].col + self.cells[i].row, self.cells[i].col));
        ids
    }

    /// Floor tiles plus one block per active day. `anim` returns the SMIL for a block.
    pub fn grid(&self, mut anim: impl FnMut(usize) -> String) -> String {
        self.grid_with(false, |i, _| anim(i))
    }

    /// Floor tiles plus the blocks of every active day. With `layers` a day is drawn
    /// as one block per level, darkest on top, so each can appear on its own;
    /// `anim` gets the day and the level of the block it animates.
    pub fn grid_with(&self, layers: bool, mut anim: impl FnMut(usize, usize) -> String) -> String {
        let mut out = String::new();
        for i in self.draw_order() {
            let c = &self.cells[i];
            let (x, y) = self.pos(c.col as f64, c.row as f64);
            let _ = write!(
                out,
                r#"<g transform="translate({x:.1},{y:.1})"><title>{} contributions on {}</title>{}"#,
                c.count,
                c.date,
                self.shape("l0", 0, 1.0)
            );
            // days without contributions keep only their floor tile
            let first = if layers { 1 } else { c.level.max(1) };
            let last = c.level;
            for level in first..=last {
                let _ = write!(
                    out,
                    r#"<g class="blk">{}{}</g>"#,
                    self.shape(&format!("l{level}"), level, 1.0),
                    anim(i, level)
                );
            }
            out.push_str("</g>");
        }
        out
    }

    fn labels(&self) -> String {
        let mut out = String::new();
        let mut last = ("", -9i64);
        for c in &self.cells {
            let month: usize = c.date[5..7].parse().unwrap_or(1);
            let name = MONTHS[month - 1];
            if name == last.0 || (c.row != 0 && c.col != 0) {
                continue;
            }
            if c.col as i64 - last.1 >= 3 {
                let (x, y) = match self.view {
                    ArcadeView::Flat => self.pos(c.col as f64, -1.0),
                    ArcadeView::Iso => self.pos(c.col as f64, 9.6),
                };
                let _ = write!(
                    out,
                    r#"<text class="m" x="{:.1}" y="{:.1}">{name}</text>"#,
                    x - 8.0,
                    y + 4.0
                );
                last = (name, c.col as i64);
            }
        }
        if self.view == ArcadeView::Flat {
            for (row, name) in [(1, "Mon"), (3, "Wed"), (5, "Fri")] {
                let (_, y) = self.pos(0.0, row as f64);
                let _ = write!(
                    out,
                    r#"<text class="m" x="36" y="{:.1}">{name}</text>"#,
                    y + 4.0
                );
            }
        }
        out
    }

    /// The whole SVG: title, labels, the grid, the moving parts and the legend.
    pub fn page(&self, caption: &str, grid: &str, actors: &str) -> String {
        let (w, h) = (self.width, self.height);
        let shown = self.shown_width;
        let shown_height = (h * shown / w).round();
        let mut legend = String::new();
        // a theme with four levels has one swatch less, moved right to fill the gap
        let swatches = self.theme.level_count() + 1;
        let shift = (6 - swatches) as f64 * 21.0;
        for i in 0..swatches {
            let _ = write!(
                legend,
                r#"<rect class="l{i}" x="{:.0}" y="{:.0}" width="15" height="15" rx="3"/>"#,
                w - 190.0 + shift + i as f64 * 21.0,
                h - 39.0
            );
        }
        let border = if self.hide_border {
            ""
        } else {
            r#" style="stroke:var(--muted);stroke-opacity:.35""#
        };
        let title = format!(
            "{}: {} contributions in the last year",
            escape(&self.login),
            self.total
        );
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{shown:.0}" height="{shown_height:.0}" viewBox="0 0 {w:.0} {h:.0}" role="img" aria-label="{title}"><style>{}</style><rect class="bg" x=".5" y=".5" width="{:.0}" height="{:.0}" rx="16"{border}/><text class="t title" x="32" y="46">{title}</text>{}{grid}<g class="actor">{actors}</g><text class="m" x="32" y="{:.0}">{caption}</text><text class="m" x="{:.0}" y="{:.0}" text-anchor="end">Less</text>{legend}<text class="m" x="{:.0}" y="{:.0}">More</text></svg>"#,
            self.theme.css(),
            w - 1.0,
            h - 1.0,
            self.labels(),
            h - 27.0,
            w - 198.0 + shift,
            h - 27.0,
            w - 56.0,
            h - 27.0,
        )
    }
}

pub(super) fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Keyframes on one looping timeline, in seconds.
pub struct Track {
    keys: Vec<(f64, String)>,
}

impl Track {
    pub fn new(start: impl Into<String>) -> Self {
        Track {
            keys: vec![(0.0, start.into())],
        }
    }
    pub fn at(&mut self, t: f64, v: impl Into<String>) {
        let t = t.max(self.keys[self.keys.len() - 1].0);
        self.keys.push((t, v.into()));
    }
    pub fn last(&self) -> String {
        self.keys[self.keys.len() - 1].1.clone()
    }

    fn lists(&self, dur: f64) -> (String, String) {
        let mut keys = self.keys.clone();
        keys.push((dur, self.last()));
        let values: Vec<&str> = keys.iter().map(|k| k.1.as_str()).collect();
        let times: Vec<String> = keys
            .iter()
            .map(|k| format!("{:.5}", (k.0 / dur).min(1.0)))
            .collect();
        (values.join(";"), times.join(";"))
    }

    pub fn attr(&self, name: &str, dur: f64, discrete: bool) -> String {
        let (v, t) = self.lists(dur);
        let mode = if discrete { "discrete" } else { "linear" };
        format!(
            r#"<animate attributeName="{name}" calcMode="{mode}" values="{v}" keyTimes="{t}" dur="{dur:.2}s" repeatCount="indefinite"/>"#
        )
    }

    pub fn translate(&self, dur: f64) -> String {
        let (v, t) = self.lists(dur);
        format!(
            r#"<animateTransform attributeName="transform" type="translate" values="{v}" keyTimes="{t}" dur="{dur:.2}s" repeatCount="indefinite"/>"#
        )
    }

    /// Angles in degrees that change smoothly.
    pub fn tilt(&self, dur: f64) -> String {
        let (v, t) = self.lists(dur);
        format!(
            r#"<animateTransform attributeName="transform" type="rotate" values="{v}" keyTimes="{t}" dur="{dur:.2}s" repeatCount="indefinite"/>"#
        )
    }

    /// Angles in degrees that change in steps: a value holds until the next key.
    pub fn rotate(&self, dur: f64) -> String {
        let (v, t) = self.lists(dur);
        format!(
            r#"<animateTransform attributeName="transform" type="rotate" calcMode="discrete" values="{v}" keyTimes="{t}" dur="{dur:.2}s" repeatCount="indefinite"/>"#
        )
    }
}

pub fn xy(p: (f64, f64)) -> String {
    format!("{:.1},{:.1}", p.0, p.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::CardOptions;
    use chrono::NaiveDate;

    fn levels(counts: &[u32]) -> Vec<usize> {
        let first = NaiveDate::from_ymd_opt(2025, 3, 5).unwrap();
        let calendar = ContributionCalendar {
            login: "octocat".into(),
            name: None,
            days: (0..)
                .zip(counts)
                .map(|(i, &c)| (first + chrono::Duration::days(i), c))
                .collect(),
        };
        let options = ArcadeOptions::from_query("theme=dark").unwrap();
        let scene = Scene::new(&calendar, CardOptions::default(), &options);
        scene.cells.iter().map(|c| c.level).collect()
    }

    #[test]
    fn a_steady_busy_year_is_not_drawn_as_a_quiet_one() {
        assert_eq!(levels(&[100, 100, 0, 100]), [5, 5, 0, 5]);
        assert_eq!(levels(&[1, 1, 0, 1]), [1, 1, 0, 1]);
    }
}
