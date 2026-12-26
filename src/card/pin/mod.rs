//! The pin card: one repository with its description, language, stars and
//! forks. Everything it needs lives in this folder.
//!
//! - `theme.rs`: the card's own themes ([`PIN_THEMES`], 75 of them)
//! - `options.rs`: the options read from a query ([`PinOptions`])
//! - `data.rs`: what GitHub says about the repository ([`PinData`]) and the
//!   language colors (`language_colors.json`)
//! - `emoji.rs`: `:rocket:` style shortcodes in descriptions
//! - `icons.rs`: the icons of the card
//! - `locale.rs`: the words of the card (`locale=`): the badges, "no description" and the
//!   labels read out to screen readers
//! - `render.rs`: the SVG ([`render_pin`])
//!
//! - `server.rs`: the routes, the card and the API lists (part of
//!   `repobeats-server`, not of the library)
//! - `page.html`: the page that builds the card URL, served at `/pin`
//!
//! The data is fetched by `Collector::pin` in `src/collector.rs`; the server around
//! it is `src/server/main.rs`. The card is the pin card of
//! [github-readme-stats](https://github.com/anuraghazra/github-readme-stats)
//! (`/api/pin`, MIT, see `THIRD_PARTY_NOTICES.md`).

mod data;
mod emoji;
mod icons;
mod locale;
mod options;
mod render;
mod theme;

pub use data::{PinData, PinLanguage, language_color};
pub(crate) use emoji::parse_emojis;
pub use locale::{PIN_LOCALES, PinLocale, parse_pin_locale};
pub use options::{MAX_DESCRIPTION_LINES, PIN_CARD_WIDTH, PinColors, PinOptions};
pub use render::render_pin;
pub use theme::{PIN_THEMES, PinTheme};
