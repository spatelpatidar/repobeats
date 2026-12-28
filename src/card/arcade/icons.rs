//! The small pictures of the dropdowns: one per game and one per crane choice.
//! The API sends them as data URIs, so a page or an app only has to show them.

/// The picture of a game (`snake`) or of a crane choice (`view-3d`), as a
/// `data:image/svg+xml,` URI. `None` for a key without a picture.
pub fn arcade_icon(key: &str) -> Option<String> {
    let (background, body) = match key {
        "crane" => (
            "#1b2433",
            r#"<path d='M5 14V3H18' fill='none' stroke='#f5c542' stroke-width='1.6' stroke-linecap='round' stroke-linejoin='round'/><path d='M5 6L8 3' fill='none' stroke='#f5c542' stroke-width='1' stroke-linecap='round' stroke-linejoin='round'/><path d='M14 3V8' fill='none' stroke='#c9d1d9' stroke-width='0.8' stroke-linecap='round' stroke-linejoin='round'/><rect x='11' y='8' width='6' height='3.5' fill='#ff8a3d'/><rect x='9' y='12' width='5' height='3' fill='#39d353'/><rect x='15' y='12' width='5' height='3' fill='#4a9eff'/>"#,
        ),
        "snake" => (
            "#0f2417",
            r#"<path d='M3 12H8V5H14V9H17' fill='none' stroke='#39d353' stroke-width='2.6' stroke-linecap='round' stroke-linejoin='round'/><circle cx='17' cy='9' r='1.8' fill='#7ee787'/><circle cx='19' cy='4' r='1.6' fill='#ff5d5d'/>"#,
        ),
        "bricks" => (
            "#1d1630",
            r#"<rect x='2' y='2' width='5' height='2.5' fill='#ff5d5d'/><rect x='8.5' y='2' width='5' height='2.5' fill='#ff8a3d'/><rect x='15' y='2' width='5' height='2.5' fill='#f5c542'/><rect x='2' y='5.5' width='5' height='2.5' fill='#39d353'/><rect x='15' y='5.5' width='5' height='2.5' fill='#4a9eff'/><circle cx='11' cy='9.5' r='1.5' fill='#ffffff'/><rect x='7' y='13' width='8' height='1.8' fill='#c9d1d9'/>"#,
        ),
        "pacman" => (
            "#05071a",
            r#"<path d='M2 3H20M2 13H20' fill='none' stroke='#3b5bff' stroke-width='1.6' stroke-linecap='round' stroke-linejoin='round'/><path d='M8 6.5V9.5M14 6.5V9.5' fill='none' stroke='#3b5bff' stroke-width='1.6' stroke-linecap='round' stroke-linejoin='round'/><circle cx='3.5' cy='8' r='1' fill='#ffd9a0'/><circle cx='11' cy='8' r='2' fill='#ffd9a0'/><circle cx='18.5' cy='8' r='1' fill='#ffd9a0'/>"#,
        ),
        "tetris" => (
            "#141822",
            r#"<rect x='3' y='10' width='4' height='4' fill='#4a9eff'/><rect x='7' y='10' width='4' height='4' fill='#4a9eff'/><rect x='11' y='10' width='4' height='4' fill='#4a9eff'/><rect x='7' y='6' width='4' height='4' fill='#4a9eff'/><rect x='15' y='10' width='4' height='4' fill='#f5c542'/><rect x='15' y='6' width='4' height='4' fill='#f5c542'/><rect x='9' y='1' width='4' height='4' fill='#c678dd'/><path d='M3 10H19M7 6V14M11 6V14M15 6V14M15 10H19' fill='none' stroke='#141822' stroke-width='0.6' stroke-linecap='round' stroke-linejoin='round'/>"#,
        ),
        "race" => (
            "#2b2f36",
            r#"<path d='M2 2H20M2 14H20' fill='none' stroke='#ffffff' stroke-width='1' stroke-linecap='round' stroke-linejoin='round'/><path d='M3 8H5M17 8H20' fill='none' stroke='#f5c542' stroke-width='1' stroke-linecap='round' stroke-linejoin='round'/><rect x='7' y='5' width='9' height='5' fill='#ff5d5d'/><rect x='10' y='6' width='3' height='3' fill='#9fd3ff'/><rect x='8' y='3.8' width='2.5' height='1.4' fill='#0b0d10'/><rect x='13' y='3.8' width='2.5' height='1.4' fill='#0b0d10'/><rect x='8' y='9.8' width='2.5' height='1.4' fill='#0b0d10'/><rect x='13' y='9.8' width='2.5' height='1.4' fill='#0b0d10'/>"#,
        ),
        "fishing" => (
            "#8fd0f2",
            r#"<rect x='0' y='8' width='22' height='8' fill='#1565a8'/><path d='M2 7L13 2' fill='none' stroke='#6b4a2b' stroke-width='1.2' stroke-linecap='round' stroke-linejoin='round'/><path d='M13 2V10' fill='none' stroke='#ffffff' stroke-width='0.7' stroke-linecap='round' stroke-linejoin='round'/><path d='M9 12q3-3 7 0q-4 3-7 0z' fill='#ff8a3d'/><path d='M16 12l3-2.4v4.8z' fill='#ff8a3d'/><circle cx='11' cy='11.6' r='0.6' fill='#10202c'/>"#,
        ),
        "forest" => (
            "#cdeafe",
            r#"<rect x='0' y='13' width='22' height='3' fill='#5a8f3c'/><rect x='6' y='10' width='2' height='4' fill='#7a5230'/><path d='M7 1.5L12 11H2z' fill='#2e7d32'/><rect x='15' y='11' width='1.6' height='3' fill='#7a5230'/><path d='M15.8 5L20 12h-8.4z' fill='#43a047'/>"#,
        ),
        "aquarium" => (
            "#0b4f7a",
            r#"<rect x='0' y='13' width='22' height='3' fill='#d9b77a'/><path d='M4 13q-2-3 0-5t0-4' fill='none' stroke='#39d353' stroke-width='1.4' stroke-linecap='round' stroke-linejoin='round'/><path d='M18 13q2-3 0-5' fill='none' stroke='#7ee787' stroke-width='1.4' stroke-linecap='round' stroke-linejoin='round'/><path d='M7 7q4-4 8 0q-4 4-8 0z' fill='#f5c542'/><path d='M14.5 7l3-2.5v5z' fill='#f5c542'/><circle cx='9.5' cy='6.5' r='0.7' fill='#10202c'/><circle cx='17' cy='2.8' r='1' fill='#bfe9ff'/>"#,
        ),
        "city" => (
            "#141a3a",
            r#"<circle cx='18' cy='3.5' r='1.8' fill='#f5e6a8'/><rect x='2' y='7' width='5' height='9' fill='#3a4a7a'/><rect x='8' y='3' width='6' height='13' fill='#51639c'/><rect x='15' y='9' width='5' height='7' fill='#3a4a7a'/><rect x='3.2' y='9' width='1.2' height='1.4' fill='#ffd866'/><rect x='3.2' y='12' width='1.2' height='1.4' fill='#ffd866'/><rect x='9.4' y='5' width='1.2' height='1.4' fill='#ffd866'/><rect x='11.6' y='8' width='1.2' height='1.4' fill='#ffd866'/><rect x='9.4' y='11' width='1.2' height='1.4' fill='#ffd866'/><rect x='16.4' y='11' width='1.2' height='1.4' fill='#ffd866'/><rect x='16.4' y='13.5' width='1.2' height='1.4' fill='#ffd866'/>"#,
        ),
        "view-flat" => (
            "#1b2433",
            r#"<rect x='3' y='11' width='3.5' height='3.5' fill='#39d353'/><rect x='7' y='11' width='3.5' height='3.5' fill='#26a641'/><rect x='11' y='11' width='3.5' height='3.5' fill='#39d353'/><rect x='15' y='11' width='3.5' height='3.5' fill='#26a641'/><rect x='3' y='7' width='3.5' height='3.5' fill='#26a641'/><rect x='7' y='7' width='3.5' height='3.5' fill='#39d353'/><rect x='11' y='7' width='3.5' height='3.5' fill='#26a641'/><rect x='7' y='3' width='3.5' height='3.5' fill='#39d353'/>"#,
        ),
        "view-3d" => (
            "#1b2433",
            r#"<path d='M11 1.5L18 5L11 8.5L4 5z' fill='#7ee787'/><path d='M4 5L11 8.5V15L4 11.5z' fill='#26a641'/><path d='M18 5L11 8.5V15L18 11.5z' fill='#1a7f37'/>"#,
        ),
        "fill-layers" => (
            "#1b2433",
            r#"<rect x='3' y='11' width='3.5' height='3.5' fill='#39d353'/><rect x='7' y='11' width='3.5' height='3.5' fill='#39d353'/><rect x='11' y='11' width='3.5' height='3.5' fill='#39d353'/><rect x='15' y='11' width='3.5' height='3.5' fill='#39d353'/><rect x='3' y='7' width='3.5' height='3.5' fill='#ff8a3d'/>"#,
        ),
        "fill-columns" => (
            "#1b2433",
            r#"<rect x='7' y='11' width='3.5' height='3.5' fill='#39d353'/><rect x='7' y='7' width='3.5' height='3.5' fill='#39d353'/><rect x='7' y='3' width='3.5' height='3.5' fill='#39d353'/><rect x='15' y='11' width='3.5' height='3.5' fill='#39d353'/><rect x='15' y='7' width='3.5' height='3.5' fill='#ff8a3d'/>"#,
        ),
        "fill-weeks" => (
            "#1b2433",
            r#"<rect x='3' y='11' width='3.5' height='3.5' fill='#39d353'/><rect x='11' y='11' width='3.5' height='3.5' fill='#39d353'/><rect x='15' y='7' width='3.5' height='3.5' fill='#4a9eff'/><rect x='7' y='3' width='3.5' height='3.5' fill='#ff8a3d'/>"#,
        ),
        "pick-multiple" => (
            "#1b2433",
            r#"<path d='M3 1.5H19M11 1.5V5' fill='none' stroke='#f5c542' stroke-width='1.2'/><rect x='8' y='5' width='6' height='3' fill='#ff8a3d'/><rect x='8' y='8.5' width='6' height='3' fill='#ff8a3d'/><rect x='8' y='12' width='6' height='3' fill='#ff8a3d'/>"#,
        ),
        "pick-single" => (
            "#1b2433",
            r#"<path d='M3 1.5H19M11 1.5V5' fill='none' stroke='#f5c542' stroke-width='1.2'/><rect x='8' y='5' width='6' height='3' fill='#ff8a3d'/><rect x='8' y='12' width='6' height='3' fill='#39d353'/>"#,
        ),
        _ => return None,
    };
    let svg = format!(
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 22 16'>\
         <rect width='22' height='16' fill='{background}'/>{body}</svg>"
    );
    // `%` goes first, so the other escapes are not escaped again
    let escaped = svg
        .replace('%', "%25")
        .replace('#', "%23")
        .replace('<', "%3C")
        .replace('>', "%3E");
    Some(format!("data:image/svg+xml,{escaped}"))
}
