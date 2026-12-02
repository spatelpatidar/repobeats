//! Options of the activity card, read from a URL query or the CLI.
//!
//! | Name     | Meaning                                                            | Default |
//! |----------|--------------------------------------------------------------------|---------|
//! | `repo`   | `owner/name`, or a name plus `user`/`username`/`owner`             | required|
//! | `period` | Days compared: 7, 14, 30, 90, 180 or 365                           | `30`    |
//! | `theme`  | One of the card's own themes, see [`super::ACTIVITY_THEMES`]       | `light` |
//! | `colors` | 4 or 5 hex codes that replace the theme (see `ColorScheme`)        | theme   |
//! | `size`   | `small`, `medium` or `large`                                       | `medium`|
//! | `animate`| Play the entrance and looping animations                           | `true`  |
//!
//! The values land in [`crate::card::CardOptions`], which the renderer reads.

use super::theme::{ACTIVITY_THEMES, ActivityTheme};
use crate::card::CardTheme;

/// Reads the `theme` of the activity card. Only its own themes are accepted,
/// with no case folding.
pub fn parse_theme(value: &str) -> Option<CardTheme> {
    let value = value.trim();
    let theme = ACTIVITY_THEMES.iter().find(|theme| theme.id == value)?;
    CardTheme::ALL.into_iter().find(|own| own.id() == theme.id)
}

/// `light, dark, ...` for the error message of a bad `theme`.
pub fn theme_ids() -> String {
    ACTIVITY_THEMES
        .iter()
        .map(|theme: &ActivityTheme| theme.id)
        .collect::<Vec<_>>()
        .join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_its_own_themes_only() {
        assert_eq!(parse_theme("dracula"), Some(CardTheme::Dracula));
        assert_eq!(parse_theme(" nord "), Some(CardTheme::Nord));
        assert_eq!(parse_theme("Dracula"), None);
        assert_eq!(parse_theme("radical"), None);
        assert!(theme_ids().starts_with("light, dark"));
    }
}
