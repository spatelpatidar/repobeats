use std::{borrow::Cow, fmt::Write as _};
use svg::node::element::Rectangle;

use super::{CardOptions, CardStyle, CardTheme, ColorScheme, Fill, Rgb};

mod helpers;
pub(crate) use helpers::{INNER, Label, compact, ellipsize, finish, label, plain, relative};

pub(crate) const BASE_STYLE: &str = r#".sans{font-family:-apple-system,BlinkMacSystemFont,"Segoe UI",Helvetica,Arial,sans-serif,"Apple Color Emoji","Segoe UI Emoji"}.mono{font-family:ui-monospace,SFMono-Regular,"SF Mono",Menlo,Consolas,"Liberation Mono",monospace;font-size:12px;letter-spacing:-.5px}.bold{font-weight:500}.small{font-size:14px}.smaller{font-size:12px}.glow{paint-order:stroke}"#;

/// Entrance animations (panels rise in, bars grow, the language bar wipes in)
/// and two slow loops (a ping ring around the header icon, a bobbing trend
/// arrow). Delay classes `.dN` stagger panels, `.wN` stagger bars and cells.
/// `prefers-reduced-motion` turns it all off and shows the finished card.
fn animation_css() -> String {
    let mut css = String::from(
        ".in{animation:rise .5s ease-out both}\
         @keyframes rise{from{opacity:0;transform:translateY(8px)}}\
         .cell{animation:fade .4s ease-out both}\
         @keyframes fade{from{opacity:0}}\
         .bar{transform-box:fill-box;transform-origin:50% 100%;animation:grow .6s cubic-bezier(.2,.8,.2,1) both}\
         @keyframes grow{from{transform:scaleY(0)}}\
         .hbar,.wipe{transform-box:fill-box;transform-origin:0 50%;animation:growx .7s cubic-bezier(.2,.8,.2,1) both}\
         @keyframes growx{from{transform:scaleX(0)}}\
         .ping{opacity:0;transform-box:fill-box;transform-origin:center;animation:ping 2.8s ease-out 1s infinite}\
         @keyframes ping{0%{opacity:.7;transform:scale(1)}70%,100%{opacity:0;transform:scale(2.2)}}\
         .bob-up{animation:bob-up 2.4s ease-in-out 1.2s infinite}\
         .bob-down{animation:bob-down 2.4s ease-in-out 1.2s infinite}\
         @keyframes bob-up{0%,100%{transform:translateY(0)}50%{transform:translateY(-2px)}}\
         @keyframes bob-down{0%,100%{transform:translateY(0)}50%{transform:translateY(2px)}}",
    );
    for step in 0..=15 {
        let _ = write!(
            css,
            ".d{step}{{animation-delay:{}ms}}.w{step}{{animation-delay:{}ms}}",
            step * 70,
            350 + step * 40
        );
    }
    css.push_str("@media (prefers-reduced-motion:reduce){*{animation:none!important}}");
    css
}

/// Base styles, plus the animations when `animate` is on.
pub(crate) fn style(animate: bool) -> String {
    let mut css = BASE_STYLE.to_owned();
    if animate {
        css.push_str(&animation_css());
    }
    css
}

/// The colors of a repository card theme as `(name, color)` pairs, for the
/// params page. The names match the graph's color parameters (`bg_color`,
/// `border_color`, `title_color`, `color`, `line`, `point`, `area_color`), so
/// every page draws its theme swatches the same way. The graph's themes are
/// not here: see [`super::GraphTheme::colors`].
pub fn card_theme_colors(theme: CardTheme) -> [(&'static str, String); 7] {
    palette_colors(&Palette::for_theme(theme))
}

pub(crate) fn palette_colors(palette: &Palette) -> [(&'static str, String); 7] {
    [
        ("bg_color", palette.background.to_string()),
        ("border_color", palette.panel_stroke.to_string()),
        ("title_color", palette.accent.to_string()),
        ("color", palette.text.to_string()),
        ("line", palette.issues.main.to_string()),
        ("point", palette.accent.to_string()),
        ("area_color", palette.issues.main.to_string()),
    ]
}

/// An XML comment naming which list position became which color.
pub(crate) fn color_comment(options: &CardOptions) -> svg::node::Comment {
    svg::node::Comment::new(match &options.colors {
        Some(colors) => colors.describe(),
        None => format!("repobeats theme: {:?}", options.theme),
    })
}

/// Opens a section that slides in after `step` x 70 ms. Close it with [`end_section`].
pub(crate) fn begin_section(svg: &mut String, step: usize) {
    let _ = write!(svg, r#"<g class="in d{}">"#, step.min(15));
}

pub(crate) fn end_section(svg: &mut String) {
    svg.push_str("</g>");
}

/// The id a gradient background is declared as.
const BACKGROUND_ID: &str = "bg";

/// The `<defs>` of a gradient background set with `bg_color`, or nothing.
pub(crate) fn background_defs(style: &CardStyle) -> String {
    match style.background {
        Some(fill @ Fill::Gradient(_)) => fill.paint(BACKGROUND_ID).1,
        _ => String::new(),
    }
}

/// A data series: `main` for text and the darker bars, `light` for the lighter
/// bars, and the two stops of the icon gradient.
#[derive(Clone)]
pub(crate) struct Series {
    pub(crate) main: Cow<'static, str>,
    pub(crate) light: Cow<'static, str>,
    pub(crate) icon_from: Cow<'static, str>,
    pub(crate) icon_to: Cow<'static, str>,
}

impl Series {
    fn fixed(
        main: &'static str,
        light: &'static str,
        from: &'static str,
        to: &'static str,
    ) -> Self {
        Self {
            main: c(main),
            light: c(light),
            icon_from: c(from),
            icon_to: c(to),
        }
    }

    fn from_color(color: Rgb) -> Self {
        Self {
            main: color.to_string().into(),
            light: color.lighten(0.35).to_string().into(),
            icon_from: color.lighten(0.35).to_string().into(),
            icon_to: color.to_string().into(),
        }
    }
}

fn c(value: &'static str) -> Cow<'static, str> {
    Cow::Borrowed(value)
}

#[derive(Clone)]
pub(crate) struct Palette {
    pub(crate) background: Cow<'static, str>,
    pub(crate) panel_fill: Cow<'static, str>,
    pub(crate) panel_stroke: Cow<'static, str>,
    pub(crate) panel_highlight: Cow<'static, str>,
    pub(crate) secondary_text: Cow<'static, str>,
    pub(crate) trend_up: Cow<'static, str>,
    pub(crate) trend_down: Cow<'static, str>,
    pub(crate) contributor: Cow<'static, str>,
    pub(crate) text: Cow<'static, str>,
    pub(crate) accent: Cow<'static, str>,
    pub(crate) issues: Series,
    pub(crate) pulls: Series,
    pub(crate) pushes: Series,
    pub(crate) heart_from: Cow<'static, str>,
    pub(crate) heart_to: Cow<'static, str>,
    /// Stripe colors of the overview tiles, in tile order.
    pub(crate) stripes: [Cow<'static, str>; 8],
}

impl Palette {
    /// Series, icon and stripe colors that every built-in theme shares.
    pub(crate) fn brand() -> Self {
        Self {
            background: c("transparent"),
            panel_fill: c("none"),
            panel_stroke: c("rgba(0,0,0,0.15)"),
            panel_highlight: c("rgba(255,255,255,0.3)"),
            secondary_text: c("#777"),
            trend_up: c("#459631"),
            trend_down: c("#CF3E3E"),
            contributor: c("#487B41"),
            text: c("#24292f"),
            accent: c("#ec4899"),
            issues: Series::fixed("#406CC4", "#61adf4", "#00BCF7", "#326CE5"),
            pulls: Series::fixed("#7B58C9", "#cf54fc", "#CE5AFF", "#7C64BD"),
            pushes: Series::fixed("#BA473E", "#ff7a35", "#ff553a", "#cd2e31"),
            heart_from: c("#36C5F0"),
            heart_to: c("#55BA3C"),
            stripes: [
                c("#e3b341"),
                c("#406CC4"),
                c("#BA473E"),
                c("#7B58C9"),
                c("#459631"),
                c("#00ADD8"),
                c("#ec4899"),
                c("#ff7a35"),
            ],
        }
    }

    /// Palette from a color list. Which position does what is documented on
    /// [`ColorScheme`]. Panels, borders and muted text are mixed from
    /// background and text, so four colors are enough.
    pub(crate) fn custom(colors: &ColorScheme) -> Self {
        let dark = colors.is_dark();
        let text = colors.text;
        let tertiary = colors.tertiary_or_derived();
        let base = colors.background.unwrap_or(if dark {
            Rgb(13, 17, 23)
        } else {
            Rgb(255, 255, 255)
        });
        let (panel_fill, panel_stroke) = match colors.background {
            Some(background) => (
                background.mix(text, 0.06).to_string().into(),
                background.mix(text, 0.2).to_string().into(),
            ),
            None => (c("none"), text.rgba(0.2).into()),
        };
        let (trend_up, trend_down) = if dark {
            (c("#56d364"), c("#f85149"))
        } else {
            (c("#459631"), c("#CF3E3E"))
        };
        Self {
            background: colors
                .background
                .map_or(c("transparent"), |color| color.to_string().into()),
            panel_fill,
            panel_stroke,
            panel_highlight: if dark {
                c("rgba(255,255,255,0.06)")
            } else {
                c("rgba(255,255,255,0.3)")
            },
            secondary_text: base.mix(text, 0.6).to_string().into(),
            trend_up,
            trend_down,
            contributor: colors.primary.to_string().into(),
            text: text.to_string().into(),
            accent: colors.primary.to_string().into(),
            issues: Series::from_color(colors.primary),
            pulls: Series::from_color(colors.secondary),
            pushes: Series::from_color(tertiary),
            heart_from: colors.primary.to_string().into(),
            heart_to: colors.secondary.to_string().into(),
            stripes: [
                colors.primary,
                colors.secondary,
                tertiary,
                colors.primary,
                colors.secondary,
                tertiary,
                colors.primary,
                colors.secondary,
            ]
            .map(|color| color.to_string().into()),
        }
    }

    /// This palette with the colors set one by one (`bg_color`, ...) put on
    /// top. A gradient background is painted as `url(#bg)`: the card adds the
    /// `<defs>` with [`background_defs`].
    pub(crate) fn styled(mut self, style: &CardStyle) -> Self {
        if let Some(fill) = style.background {
            self.background = fill.paint(BACKGROUND_ID).0.into();
        }
        let hex = |color: Rgb| -> Cow<'static, str> { color.to_string().into() };
        if let Some(color) = style.border {
            self.panel_stroke = hex(color);
        }
        if let Some(color) = style.panel {
            self.panel_fill = hex(color);
        }
        if let Some(color) = style.title {
            self.accent = hex(color);
        }
        if let Some(color) = style.text {
            self.text = hex(color);
        }
        if let Some(color) = style.muted {
            self.secondary_text = hex(color);
        }
        if let Some(color) = style.primary {
            self.issues = Series::from_color(color);
            self.contributor = hex(color);
            self.heart_from = hex(color);
            for index in [0, 3, 6] {
                self.stripes[index] = hex(color);
            }
        }
        if let Some(color) = style.secondary {
            self.pulls = Series::from_color(color);
            self.heart_to = hex(color);
            for index in [1, 4, 7] {
                self.stripes[index] = hex(color);
            }
        }
        if let Some(color) = style.tertiary {
            self.pushes = Series::from_color(color);
            for index in [2, 5] {
                self.stripes[index] = hex(color);
            }
        }
        self
    }

    pub(crate) fn for_theme(theme: CardTheme) -> Self {
        match theme {
            CardTheme::Light => Self {
                background: c("transparent"),
                panel_fill: c("none"),
                panel_stroke: c("rgba(0,0,0,0.15)"),
                panel_highlight: c("rgba(255,255,255,0.3)"),
                secondary_text: c("#777"),
                trend_up: c("#459631"),
                trend_down: c("#CF3E3E"),
                contributor: c("#487B41"),
                text: c("#24292f"),
                accent: c("#ec4899"),
                ..Self::brand()
            },
            CardTheme::Dark => Self {
                background: c("#0d1117"),
                panel_fill: c("#161b22"),
                panel_stroke: c("#30363d"),
                panel_highlight: c("rgba(255,255,255,0.08)"),
                secondary_text: c("#8b949e"),
                trend_up: c("#56d364"),
                trend_down: c("#f85149"),
                contributor: c("#7ee787"),
                text: c("#e6edf3"),
                accent: c("#ec4899"),
                ..Self::brand()
            },
            CardTheme::GithubDimmed => Self {
                background: c("#22272e"),
                panel_fill: c("#2d333b"),
                panel_stroke: c("#444c56"),
                panel_highlight: c("rgba(255,255,255,0.06)"),
                secondary_text: c("#768390"),
                trend_up: c("#57ab5a"),
                trend_down: c("#e5534b"),
                contributor: c("#6bc46d"),
                text: c("#adbac7"),
                accent: c("#e275ad"),
                ..Self::brand()
            },
            CardTheme::Dracula => Self {
                background: c("#282a36"),
                panel_fill: c("#21222c"),
                panel_stroke: c("#44475a"),
                panel_highlight: c("rgba(255,255,255,0.05)"),
                secondary_text: c("#6272a4"),
                trend_up: c("#50fa7b"),
                trend_down: c("#ff5555"),
                contributor: c("#50fa7b"),
                text: c("#f8f8f2"),
                accent: c("#ff79c6"),
                ..Self::brand()
            },
            CardTheme::Nord => Self {
                background: c("#2e3440"),
                panel_fill: c("#3b4252"),
                panel_stroke: c("#4c566a"),
                panel_highlight: c("rgba(255,255,255,0.05)"),
                secondary_text: c("#9aa5b8"),
                trend_up: c("#a3be8c"),
                trend_down: c("#bf616a"),
                contributor: c("#a3be8c"),
                text: c("#eceff4"),
                accent: c("#88c0d0"),
                ..Self::brand()
            },
            CardTheme::TokyoNight => Self {
                background: c("#1a1b26"),
                panel_fill: c("#24283b"),
                panel_stroke: c("#414868"),
                panel_highlight: c("rgba(255,255,255,0.05)"),
                secondary_text: c("#7982a9"),
                trend_up: c("#9ece6a"),
                trend_down: c("#f7768e"),
                contributor: c("#9ece6a"),
                text: c("#c0caf5"),
                accent: c("#bb9af7"),
                ..Self::brand()
            },
            CardTheme::SolarizedLight => Self {
                background: c("#fdf6e3"),
                panel_fill: c("#eee8d5"),
                panel_stroke: c("#d6cfb9"),
                panel_highlight: c("rgba(255,255,255,0.4)"),
                secondary_text: c("#657b83"),
                trend_up: c("#859900"),
                trend_down: c("#dc322f"),
                contributor: c("#859900"),
                text: c("#586e75"),
                accent: c("#d33682"),
                ..Self::brand()
            },
        }
    }
}

pub(crate) fn panel(svg: &mut String, x: u32, y: u32, width: u32, height: u32, palette: &Palette) {
    let panel = Rectangle::new()
        .set("x", f64::from(x) + 0.5)
        .set("y", f64::from(y) + 0.5)
        .set("width", width)
        .set("height", height)
        .set("rx", 4.5)
        .set("fill", palette.panel_fill.to_string())
        .set("stroke", palette.panel_stroke.to_string());
    let highlight = Rectangle::new()
        .set("x", f64::from(x) + 0.5)
        .set("y", f64::from(y) + 0.5)
        .set("width", width)
        .set("height", height)
        .set("rx", 4.5)
        .set("fill", "none")
        .set("stroke", palette.panel_highlight.to_string());
    svg.push_str(&panel.to_string());
    svg.push_str(&highlight.to_string());
}

pub(crate) fn opacity(value: u32, max: u32) -> f64 {
    if max == 0 || value == 0 {
        0.2
    } else {
        (0.2 + f64::from(value) / f64::from(max) * 0.8).clamp(0.2, 1.0)
    }
}

pub(crate) fn truncate_name(name: &str) -> String {
    let mut chars = name.chars();
    let short = chars.by_ref().take(16).collect::<String>();
    if chars.next().is_some() {
        format!("{}…", short.chars().take(15).collect::<String>())
    } else {
        short
    }
}
