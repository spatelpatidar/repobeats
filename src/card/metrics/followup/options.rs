//! The options of the card, read from a query or the `metrics_followup_options`
//! action input. The names are those of the plugin without `plugin_followup_`.
//!
//! | Option | Values |
//! | --- | --- |
//! | `theme` | an overview card theme |
//! | `sections` | `repositories` (the default), `user` |
//! | `indepth` | `true` splits the repository numbers into community and collaborators |
//! | `archived` | `false` leaves archived repositories out (`true`) |
//! | `hide_border` | `true`, `false` |

use crate::{
    card::{OverviewTheme, parse_overview_theme},
    params::{ParamError, invalid, parse_bool},
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MetricsFollowupSection {
    /// Issues and pull requests on the user's repositories.
    Repositories,
    /// Those the user opened, anywhere.
    User,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MetricsFollowupOptions {
    pub theme: &'static OverviewTheme,
    pub sections: Vec<MetricsFollowupSection>,
    pub indepth: bool,
    pub archived: bool,
    pub hide_border: bool,
}

impl Default for MetricsFollowupOptions {
    fn default() -> Self {
        Self {
            theme: OverviewTheme::default_theme(),
            sections: vec![MetricsFollowupSection::Repositories],
            indepth: false,
            archived: true,
            hide_border: false,
        }
    }
}

fn sections(value: &str) -> Result<Vec<MetricsFollowupSection>, ParamError> {
    let mut list = Vec::new();
    for entry in value.split([',', '\n']).map(str::trim) {
        let section = match entry.to_ascii_lowercase().as_str() {
            "" => continue,
            "repositories" => MetricsFollowupSection::Repositories,
            "user" => MetricsFollowupSection::User,
            _ => return Err(invalid("sections", value, "use repositories, user")),
        };
        if !list.contains(&section) {
            list.push(section);
        }
    }
    if list.is_empty() {
        list.push(MetricsFollowupSection::Repositories);
    }
    Ok(list)
}

impl MetricsFollowupOptions {
    /// Reads a URL query such as `sections=repositories,user&indepth=true`.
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
                "sections" => options.sections = sections(value)?,
                "indepth" => options.indepth = parse_bool("indepth", value)?,
                "archived" => options.archived = parse_bool("archived", value)?,
                "hide_border" => options.hide_border = parse_bool("hide_border", value)?,
                _ => {}
            }
        }
        Ok(options)
    }

    pub fn shows(&self, section: MetricsFollowupSection) -> bool {
        self.sections.contains(&section)
    }

    /// Everything that changes what is asked of GitHub, for a cache key.
    pub fn collection_key(&self) -> String {
        format!("{:?}|{}|{}", self.sections, self.indepth, self.archived)
    }
}
