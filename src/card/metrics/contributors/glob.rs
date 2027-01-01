//! A small glob: `*` and `?` stay inside one folder, `**` crosses folders.
//! Letter case is ignored. The patterns come from a URL, so the matching takes
//! at most `pattern length x path length` steps.

/// Whether `path` matches `pattern`.
pub fn glob_match(pattern: &str, path: &str) -> bool {
    let pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    // `reached[j]`: the folders of the pattern so far cover `path[..j]`
    let mut reached = vec![false; path.len() + 1];
    reached[0] = true;
    for (index, part) in pattern.iter().enumerate() {
        let mut next = vec![false; path.len() + 1];
        if *part == "**" {
            // a `**` at the end needs at least one name left to cover
            let last = index + 1 == pattern.len();
            let mut any = false;
            for j in 0..=path.len() {
                if last {
                    next[j] = any;
                    any |= reached[j];
                } else {
                    any |= reached[j];
                    next[j] = any;
                }
            }
        } else {
            for j in 0..path.len() {
                next[j + 1] = reached[j] && segment(part, path[j]);
            }
        }
        reached = next;
    }
    reached[path.len()]
}

/// One name against one part of a pattern, without `/`.
fn segment(pattern: &str, name: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().flat_map(char::to_lowercase).collect();
    let name: Vec<char> = name.chars().flat_map(char::to_lowercase).collect();
    let (mut p, mut n) = (0, 0);
    let mut star = None;
    while n < name.len() {
        match pattern.get(p) {
            Some('*') => {
                star = Some((p, n));
                p += 1;
            }
            Some(&c) if c == '?' || c == name[n] => {
                p += 1;
                n += 1;
            }
            _ => match star {
                Some((at, from)) => {
                    p = at + 1;
                    n = from + 1;
                    star = Some((at, from + 1));
                }
                None => return false,
            },
        }
    }
    pattern[p..].iter().all(|c| *c == '*')
}
