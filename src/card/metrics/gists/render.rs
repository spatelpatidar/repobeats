//! The SVG, laid out like the plugin's classic template: a title and two columns
//! of numbers.

use std::fmt::Write as _;

use super::{data::MetricsGistsData, icons, options::MetricsGistsOptions};
use crate::card::{
    CardOptions,
    metrics::look::{WIDTH, document, icon, look_of, plural},
};

/// Draws the gists of `data`.
pub fn render_metrics_gists(
    data: &MetricsGistsData,
    card: CardOptions,
    options: &MetricsGistsOptions,
) -> String {
    let look = look_of(&card, options.theme);
    let mut body = icon(icons::GIST, 13, 10, 16, &look.muted);
    let _ = write!(
        body,
        r#"<text x="37" y="23" class="sans" font-size="16" fill="{}">{} Gist{}</text>"#,
        look.title,
        data.gists,
        plural(data.gists),
    );
    let (left, right) = (13, WIDTH / 2 + 4);
    for (path, x, y, count, word) in [
        (icons::FILE, left, 36, data.files, "File"),
        (icons::COMMENT, left, 56, data.comments, "Comment"),
        (icons::STAR, right, 36, data.stargazers, "Stargazer"),
        (icons::FORK, right, 56, data.forks, "Fork"),
    ] {
        body.push_str(&icon(path, x, y, 16, &look.muted));
        let _ = write!(
            body,
            r#"<text x="{}" y="{}" class="sans" font-size="14" fill="{}">{count} {word}{}</text>"#,
            x + 24,
            y + 13,
            look.text,
            plural(count),
        );
    }
    let mut height = 82;
    if data.truncated {
        let _ = write!(
            body,
            r#"<text x="13" y="88" class="sans" font-size="11" fill="{}">Counted from the latest 1,000 gists</text>"#,
            look.muted,
        );
        height += 16;
    }
    let label = format!("Gists of {}", data.login);
    document(
        &body,
        height,
        &label,
        &look,
        &card,
        options.theme,
        options.hide_border,
    )
}
