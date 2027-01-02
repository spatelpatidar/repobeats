//! Files and lines the card never shows. A best effort, not a secret scanner: it
//! only keeps the card from putting an obvious mistake on display.

/// Generated, bundled and key files.
pub(crate) fn skip_file(path: &str) -> bool {
    let path = path.to_ascii_lowercase();
    let name = path.rsplit('/').next().unwrap_or(&path);
    name.starts_with(".env")
        || name.starts_with("id_rsa")
        || name.starts_with("id_ed25519")
        || [
            ".lock",
            ".pem",
            ".key",
            ".p12",
            ".pfx",
            ".keystore",
            ".svg",
            ".map",
            ".tfvars",
            "-lock.json",
            "-lock.yaml",
            "go.sum",
        ]
        .iter()
        .any(|end| name.ends_with(end))
        || name.contains(".min.")
        || ["secret", "credential"]
            .iter()
            .any(|word| name.contains(word))
        || ["node_modules/", "vendor/", "dist/"]
            .iter()
            .any(|folder| path.starts_with(folder) || path.contains(&format!("/{folder}")))
}

/// Whether `text` seems to hold a key, token or password.
pub(super) fn looks_secret(text: &str) -> bool {
    // the start of well known tokens, with enough after it to be one
    const PREFIXES: [&str; 9] = [
        "ghp_",
        "gho_",
        "ghs_",
        "github_pat_",
        "AKIA",
        "AIza",
        "sk-",
        "xoxb-",
        "xoxp-",
    ];
    let token = PREFIXES.iter().any(|prefix| {
        text.match_indices(prefix).any(|(start, _)| {
            let before = text[..start].chars().next_back();
            let after = text[start + prefix.len()..]
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
                .count();
            !before.is_some_and(|c| c.is_ascii_alphanumeric()) && after >= 12
        })
    });
    if token || text.contains("PRIVATE KEY-----") {
        return true;
    }
    // a password in a URL: scheme://user:password@host
    if text.split_whitespace().any(|word| {
        word.split_once("://")
            .and_then(|(_, rest)| rest.split_once('@'))
            .is_some_and(|(user, _)| user.contains(':') && !user.contains('/'))
    }) {
        return true;
    }
    // name = "a literal value" where the name says it is private
    let lower = text.to_ascii_lowercase();
    [
        "password",
        "passwd",
        "secret",
        "api_key",
        "apikey",
        "api-key",
        "token",
        "private_key",
    ]
    .iter()
    .any(|word| {
        lower.match_indices(word).any(|(start, _)| {
            let rest = &lower[start + word.len()..];
            let rest = rest.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_');
            let rest = rest.trim_start_matches(['"', '\'', ' ']);
            let Some(value) = rest.strip_prefix([':', '=']) else {
                return false;
            };
            let value = value.trim_start_matches([' ', '=', '>']);
            value.starts_with(['"', '\''])
                && value[1..]
                    .find(['"', '\''])
                    .is_some_and(|length| length >= 6)
        })
    })
}
