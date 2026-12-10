//! The overview card: stars, forks, open issues, watchers, license, language,
//! last push and latest release of a repository.

use std::fmt::Write as _;

use super::theme::OverviewTheme;
use crate::{
    card::{
        CardOptions,
        render::{
            INNER, Label, Palette, begin_section, compact, ellipsize, end_section, finish, label,
            panel, plain, relative,
        },
    },
    model::RepoOverview,
};

// ----------------------------------------------------------------- overview

struct Tile<'a> {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    stripe: &'a str,
    name: &'a str,
    value: String,
    value_size: u32,
    step: usize,
}

fn tile(svg: &mut String, tile: Tile<'_>, palette: &Palette) {
    begin_section(svg, tile.step);
    panel(svg, tile.x, tile.y, tile.width, tile.height, palette);
    write!(
        svg,
        r#"<rect x="{}" y="{}" width="3" height="{}" rx="1.5" fill="{}"/>"#,
        tile.x + 8,
        tile.y + 10,
        tile.height - 20,
        tile.stripe
    )
    .unwrap();
    label(
        svg,
        plain(
            tile.x + 20,
            tile.y + 24,
            "sans smaller",
            &palette.secondary_text,
        ),
        tile.name,
    );
    label(
        svg,
        Label {
            size: Some(tile.value_size),
            ..plain(
                tile.x + 20,
                tile.y + tile.height - 13,
                "sans bold",
                &palette.text,
            )
        },
        tile.value,
    );
    end_section(svg);
}

/// Stars, forks, open issues, watchers, license, language, last push and latest release.
pub fn render_overview(
    overview: &RepoOverview,
    options: CardOptions,
    theme: &OverviewTheme,
) -> String {
    let palette = &match &options.colors {
        Some(colors) => Palette::custom(colors),
        None => theme.palette(),
    }
    .styled(&options.style);
    let mut body = String::new();

    let header = if overview.description.is_some() {
        66
    } else {
        47
    };
    begin_section(&mut body, 0);
    panel(&mut body, 0, 0, INNER, header, palette);
    label(
        &mut body,
        plain(12, 29, "sans small bold", &palette.accent),
        overview.repository.to_string(),
    );
    if let Some(description) = &overview.description {
        label(
            &mut body,
            plain(12, 52, "sans smaller", &palette.secondary_text),
            ellipsize(description, 110),
        );
    }
    end_section(&mut body);

    let top = header + 10;
    let stripes = &palette.stripes;
    let first = [
        (&stripes[0], "Stars", compact(overview.stars)),
        (&stripes[1], "Forks", compact(overview.forks)),
        (&stripes[2], "Open issues", compact(overview.open_issues)),
        (&stripes[3], "Watchers", compact(overview.watchers)),
    ];
    for (index, (stripe, name, value)) in first.into_iter().enumerate() {
        tile(
            &mut body,
            Tile {
                x: index as u32 * 206,
                y: top,
                width: 195,
                height: 70,
                stripe,
                name,
                value,
                value_size: 26,
                step: index + 1,
            },
            palette,
        );
    }

    let second = [
        (
            &stripes[4],
            "License",
            overview
                .license
                .clone()
                .unwrap_or_else(|| "None".to_owned()),
        ),
        (
            &stripes[5],
            "Main language",
            overview
                .language
                .clone()
                .unwrap_or_else(|| "n/a".to_owned()),
        ),
        (
            &stripes[6],
            "Last push",
            overview.pushed_at.map_or_else(
                || "n/a".to_owned(),
                |at| relative(at, overview.generated_at),
            ),
        ),
        (
            &stripes[7],
            "Latest release",
            overview
                .latest_release
                .clone()
                .unwrap_or_else(|| "none".to_owned()),
        ),
    ];
    for (index, (stripe, name, value)) in second.into_iter().enumerate() {
        tile(
            &mut body,
            Tile {
                x: index as u32 * 206,
                y: top + 80,
                width: 195,
                height: 60,
                stripe,
                name,
                value: ellipsize(&value, 14),
                value_size: 16,
                step: index + 5,
            },
            palette,
        );
    }
    finish(body, top + 80 + 60 + 2, options, theme.id, palette)
}
