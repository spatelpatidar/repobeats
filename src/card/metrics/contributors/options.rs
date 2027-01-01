//! The options of the card, read from a query or the
//! `metrics_contributors_options` action input. The names are those of the
//! plugin without `plugin_contributors_`.
//!
//! | Option | Values |
//! | --- | --- |
//! | `theme` | an overview card theme |
//! | `base` | count the commits after this commit, tag or branch (the first commit) |
//! | `head` | count the commits up to this one (the default branch) |
//! | `ignored` | logins or commit emails left out, such as `dependabot[bot]` |
//! | `contributions` | `true` shows the number of commits of each |
//! | `limit` | contributors shown, 1 to 100 (100) |
//! | `sections` | `contributors` (the default), `categories` |
//! | `categories` | `Name:glob\|glob;Name:glob`, used by the `categories` section |
//! | `hide_border` | `true`, `false` |

use crate::{
    card::{OverviewTheme, parse_overview_theme},
    params::{ParamError, invalid, parse_bool},
};

pub const MAX_LIMIT: u32 = 100;
/// Categories, patterns of all of them, and characters of one: the patterns come
/// from a URL.
const MAX_CATEGORIES: usize = 8;
const MAX_GLOBS: usize = 24;
const MAX_TEXT: usize = 100;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Section {
    Contributors,
    Categories,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Category {
    pub name: String,
    pub globs: Vec<String>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetricsContributorsOptions {
    pub theme: &'static OverviewTheme,
    pub base: Option<String>,
    pub head: Option<String>,
    pub ignored: Vec<String>,
    pub contributions: bool,
    pub limit: u32,
    pub sections: Vec<Section>,
    pub categories: Vec<Category>,
    pub hide_border: bool,
}

fn category(name: &str, globs: &[&str]) -> Category {
    Category {
        name: name.to_owned(),
        globs: globs.iter().map(|glob| (*glob).to_owned()).collect(),
    }
}

impl Default for MetricsContributorsOptions {
    fn default() -> Self {
        Self {
            theme: OverviewTheme::default_theme(),
            base: None,
            head: None,
            ignored: Vec::new(),
            contributions: false,
            limit: MAX_LIMIT,
            sections: vec![Section::Contributors],
            categories: vec![
                category("📚 Documentation", &["README.md", "docs/**"]),
                category("💻 Code", &["source/**", "src/**"]),
                category("#️⃣ Others", &["**"]),
            ],
            hide_border: false,
        }
    }
}

/// A commit, tag or branch. It goes into an API address, so only the characters
/// that need no escaping there.
fn reference(name: &'static str, value: &str) -> Result<String, ParamError> {
    let fine = value.len() <= MAX_TEXT
        && !value.contains("..")
        && !value.starts_with('/')
        && !value.ends_with('/')
        && value
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-/@".contains(c));
    if fine {
        Ok(value.to_owned())
    } else {
        Err(invalid(name, value, "use a commit, tag or branch"))
    }
}

fn categories(value: &str) -> Result<Vec<Category>, ParamError> {
    let wrong = || {
        invalid(
            "categories",
            value,
            "use Name:glob|glob;Name:glob, at most 8 names and 24 globs",
        )
    };
    let mut list = Vec::new();
    let mut total = 0;
    for entry in value.split([';', '\n']).map(str::trim) {
        if entry.is_empty() {
            continue;
        }
        let (name, globs) = entry.split_once(':').ok_or_else(wrong)?;
        let name = name.trim();
        let globs: Vec<String> = globs
            .split(['|', ','])
            .map(str::trim)
            .filter(|glob| !glob.is_empty())
            .map(str::to_owned)
            .collect();
        total += globs.len();
        let long = |text: &str| text.chars().count() > MAX_TEXT;
        if name.is_empty() || long(name) || globs.is_empty() || globs.iter().any(|g| long(g)) {
            return Err(wrong());
        }
        list.push(Category {
            name: name.to_owned(),
            globs,
        });
    }
    if list.is_empty() || list.len() > MAX_CATEGORIES || total > MAX_GLOBS {
        return Err(wrong());
    }
    Ok(list)
}

fn sections(value: &str) -> Result<Vec<Section>, ParamError> {
    let mut list = Vec::new();
    for entry in value.split([',', '\n']).map(str::trim) {
        let section = match entry.to_ascii_lowercase().as_str() {
            "" => continue,
            "contributors" => Section::Contributors,
            "categories" => Section::Categories,
            _ => return Err(invalid("sections", value, "use contributors, categories")),
        };
        if !list.contains(&section) {
            list.push(section);
        }
    }
    if list.is_empty() {
        list.push(Section::Contributors);
    }
    Ok(list)
}

impl MetricsContributorsOptions {
    /// Reads a URL query such as `base=v1.0.0&contributions=true`.
    pub fn from_query(query: &str) -> Result<Self, ParamError> {
        let mut options = Self::default();
        for (name, value) in form_urlencoded::parse(query.as_bytes()) {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            match name.to_ascii_lowercase().as_str() {
                "theme" => {
                    options.theme = parse_overview_theme(value)
                        .ok_or_else(|| invalid("theme", value, "use an overview card theme"))?;
                }
                "base" => options.base = Some(reference("base", value)?),
                "head" => options.head = Some(reference("head", value)?),
                "ignored" => {
                    options.ignored = value
                        .split([',', '\n'])
                        .map(|entry| entry.trim().to_ascii_lowercase())
                        .filter(|entry| !entry.is_empty())
                        .collect();
                }
                "contributions" => options.contributions = parse_bool("contributions", value)?,
                "limit" => {
                    options.limit = value
                        .parse()
                        .ok()
                        .filter(|limit| (1..=MAX_LIMIT).contains(limit))
                        .ok_or_else(|| invalid("limit", value, "use a number from 1 to 100"))?;
                }
                "sections" => options.sections = sections(value)?,
                "categories" => options.categories = categories(value)?,
                "hide_border" => options.hide_border = parse_bool("hide_border", value)?,
                _ => {}
            }
        }
        Ok(options)
    }

    pub fn shows(&self, section: Section) -> bool {
        self.sections.contains(&section)
    }

    /// Everything that changes what is asked of GitHub, for a cache key.
    pub fn collection_key(&self) -> String {
        let categories = self.shows(Section::Categories).then_some(&self.categories);
        format!(
            "{:?}|{:?}|{:?}|{}|{:?}",
            self.base, self.head, self.ignored, self.limit, categories
        )
    }
}
