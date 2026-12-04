//! `:shortcode:` emoji in repository descriptions.
//!
//! GitHub sends a description as typed, so `:rocket:` arrives as text.
//! github-readme-stats turns shortcodes into emoji with the `emoji-name-map`
//! package, which has about 1,500 names. This list has the ones that turn up
//! most in repository descriptions. As in the original, a shortcode that is not
//! known is removed instead of being shown as text.

const EMOJI: &[(&str, &str)] = &[
    ("art", "🎨"),
    ("book", "📖"),
    ("books", "📚"),
    ("bookmark", "🔖"),
    ("bug", "🐛"),
    ("bulb", "💡"),
    ("camera", "📷"),
    ("chart_with_upwards_trend", "📈"),
    ("checkered_flag", "🏁"),
    ("clipboard", "📋"),
    ("cloud", "☁️"),
    ("computer", "💻"),
    ("construction", "🚧"),
    ("crown", "👑"),
    ("dart", "🎯"),
    ("earth_africa", "🌍"),
    ("earth_americas", "🌎"),
    ("earth_asia", "🌏"),
    ("electric_plug", "🔌"),
    ("eyes", "👀"),
    ("fire", "🔥"),
    ("gear", "⚙️"),
    ("gem", "💎"),
    ("globe_with_meridians", "🌐"),
    ("heart", "❤️"),
    ("hammer", "🔨"),
    ("hammer_and_wrench", "🛠️"),
    ("heavy_check_mark", "✔️"),
    ("information_source", "ℹ️"),
    ("key", "🔑"),
    ("link", "🔗"),
    ("lock", "🔒"),
    ("mag", "🔍"),
    ("memo", "📝"),
    ("money_with_wings", "💸"),
    ("muscle", "💪"),
    ("package", "📦"),
    ("paperclip", "📎"),
    ("pencil", "📝"),
    ("pencil2", "✏️"),
    ("point_right", "👉"),
    ("rainbow", "🌈"),
    ("recycle", "♻️"),
    ("robot", "🤖"),
    ("rocket", "🚀"),
    ("rotating_light", "🚨"),
    ("satellite", "📡"),
    ("scroll", "📜"),
    ("shield", "🛡️"),
    ("smile", "😄"),
    ("snake", "🐍"),
    ("sparkles", "✨"),
    ("star", "⭐"),
    ("star2", "🌟"),
    ("sunny", "☀️"),
    ("tada", "🎉"),
    ("thumbsup", "👍"),
    ("toolbox", "🧰"),
    ("trophy", "🏆"),
    ("warning", "⚠️"),
    ("wave", "👋"),
    ("white_check_mark", "✅"),
    ("wrench", "🔧"),
    ("zap", "⚡"),
    ("+1", "👍"),
    ("-1", "👎"),
    ("100", "💯"),
];

fn lookup(name: &str) -> &'static str {
    EMOJI
        .iter()
        .find(|(known, _)| *known == name)
        .map_or("", |(_, emoji)| emoji)
}

/// `text` with every `:name:` replaced by its emoji, or by nothing when the
/// name is not known. A name is word characters, as in the original (`\w+`),
/// plus `+` and `-` for `:+1:` and `:-1:`.
pub(super) fn parse_emojis(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == ':' {
            let mut j = i + 1;
            while j < chars.len()
                && (chars[j].is_alphanumeric() || matches!(chars[j], '_' | '+' | '-'))
            {
                j += 1;
            }
            if j > i + 1 && j < chars.len() && chars[j] == ':' {
                let name: String = chars[i + 1..j].iter().collect();
                out.push_str(lookup(&name));
                i = j + 1;
                continue;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_names_become_emoji_and_unknown_ones_vanish() {
        assert_eq!(parse_emojis("fast :zap: and :rocket:"), "fast ⚡ and 🚀");
        assert_eq!(parse_emojis("a :nope: b"), "a  b");
        assert_eq!(parse_emojis(":+1:"), "👍");
    }

    #[test]
    fn colons_that_are_not_shortcodes_stay() {
        assert_eq!(parse_emojis("key: value"), "key: value");
        assert_eq!(parse_emojis("12:30 at https://x.y"), "12:30 at https://x.y");
        assert_eq!(parse_emojis("end:"), "end:");
    }

    #[test]
    fn names_may_not_contain_spaces() {
        assert_eq!(parse_emojis("a : b : c"), "a : b : c");
    }
}
