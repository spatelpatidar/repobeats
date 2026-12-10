//! Options of the contributors card, read from a URL query or the CLI.
//!
//! | Name     | Meaning                                                            | Default |
//! |----------|--------------------------------------------------------------------|---------|
//! | `repo`   | `owner/name`, or a name plus `user`/`username`/`owner`             | required|
//! | `period` | Days compared: 7, 14, 30, 90, 180 or 365                           | `30`    |
//! | `theme`  | One of the card's own themes, see [`super::CONTRIBUTORS_THEMES`]       | `light` |
//! | `colors` | 4 or 5 hex codes that replace the theme (see `ColorScheme`)        | theme   |
//! | `size`   | `small`, `medium` or `large`                                       | `medium`|
//! | `animate`| Play the entrance and looping animations                           | `true`  |
//!
//! `theme` becomes the card's own [`ContributorsTheme`]; the other values land in
//! [`crate::card::CardOptions`], which the renderer reads.

use super::theme::{CONTRIBUTORS_THEMES, ContributorsTheme};

/// Reads the `theme` of the contributors card. Only its own themes are accepted,
/// with no case folding.
pub fn parse_theme(value: &str) -> Option<&'static ContributorsTheme> {
    let value = value.trim();
    CONTRIBUTORS_THEMES.iter().find(|theme| theme.id == value)
}

/// `light, dark, ...` for the error message of a bad `theme`.
pub fn theme_ids() -> String {
    CONTRIBUTORS_THEMES
        .iter()
        .map(|theme: &ContributorsTheme| theme.id)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_its_own_themes_only() {
        assert_eq!(
            parse_theme("dracula").map(|theme| theme.id),
            Some("dracula")
        );
        assert_eq!(parse_theme(" nord ").map(|theme| theme.id), Some("nord"));
        assert_eq!(parse_theme("Dracula"), None);
        assert_eq!(parse_theme("radical"), None);
        assert!(theme_ids().starts_with("light, dark"));
    }
}
