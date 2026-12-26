//! Who may call the data API, and how often.
//!
//! The API is `/options`, `/cards`, `/api/calendar` and `format=json` on any
//! card. A call needs the key of a user on the allow list, `REPOBEATS_API_KEYS`
//! (`name:key,name:key`), sent as `Authorization: Bearer KEY` or `X-API-Key:
//! KEY`. With an empty list the API is closed. A key has at least
//! `REPOBEATS_API_KEY_MIN` characters (24 unless set).
//!
//! The rate limit is a funnel for each user. Its mouth is wide: up to
//! `REPOBEATS_API_QUEUE` calls (20 unless set) can be inside at once. Its neck
//! is narrow: they come out one at a time, no faster than
//! `REPOBEATS_API_RATE_LIMIT` a minute (60 unless set, so one a second). A call
//! that finds the funnel full is refused with `429`.
//!
//! The card images and the pages are not part of this.

use super::*;
use tokio::sync::{Mutex as Neck, MutexGuard};
use tokio::time::{Instant as Clock, sleep_until};

const PROTECTED: [&str; 3] = ["/options", "/cards", "/api/calendar"];
/// Short keys can be guessed, so this is the least a key may have unless
/// `REPOBEATS_API_KEY_MIN` says otherwise.
const DEFAULT_MIN_KEY: u32 = 24;
const DEFAULT_PER_MINUTE: u32 = 60;
const DEFAULT_QUEUE: u32 = 20;

/// The funnel of one user.
#[derive(Default)]
struct Funnel {
    /// Calls inside: the one running and those waiting behind it.
    inside: Mutex<u32>,
    /// Held by the call that is running, so the others wait in the order they
    /// came. It keeps when the last one started.
    neck: Neck<Option<Clock>>,
}

/// A call's place in a funnel, given back when the call ends or its caller
/// goes away.
struct Place<'a>(&'a Funnel);

impl Drop for Place<'_> {
    fn drop(&mut self) {
        *self.0.inside.lock().unwrap() -= 1;
    }
}

impl Funnel {
    /// Takes a place, with the room then left, or `None` when it is full.
    fn enter(&self, capacity: u32) -> Option<(Place<'_>, u32)> {
        let mut inside = self.inside.lock().unwrap();
        if *inside >= capacity {
            return None;
        }
        *inside += 1;
        Some((Place(self), capacity - *inside))
    }

    /// Waits for this call's turn, at least `gap` after the one before started.
    /// The next call waits until the returned value is dropped.
    async fn turn(&self, gap: Duration) -> MutexGuard<'_, Option<Clock>> {
        let mut last = self.neck.lock().await;
        if let Some(started) = *last {
            sleep_until(started + gap).await;
        }
        *last = Some(Clock::now());
        last
    }
}

struct User {
    name: String,
    key: String,
    funnel: Funnel,
}

pub(crate) struct ApiAccess {
    /// Every allowed user.
    users: Vec<User>,
    /// How many calls come out of a funnel in a minute.
    per_minute: u32,
    /// How many calls a funnel holds.
    capacity: u32,
}

impl ApiAccess {
    pub(crate) fn from_env() -> Result<Self> {
        let list = env::var("REPOBEATS_API_KEYS").unwrap_or_default();
        let number = |name: &str, default: u32| match env::var(name) {
            Ok(value) => value
                .trim()
                .parse()
                .with_context(|| format!("{name} must be a number")),
            Err(_) => Ok(default),
        };
        let access = Self::new(
            &list,
            number("REPOBEATS_API_RATE_LIMIT", DEFAULT_PER_MINUTE)?,
            number("REPOBEATS_API_QUEUE", DEFAULT_QUEUE)?,
            number("REPOBEATS_API_KEY_MIN", DEFAULT_MIN_KEY)?,
        )?;
        if access.users.is_empty() {
            eprintln!("repobeats-server: the API is closed. To open it, set REPOBEATS_API_KEYS");
        }
        Ok(access)
    }

    /// Reads `name:key,name:key`. A mistake stops the server, so that nobody is
    /// left out or let in by a typo.
    fn new(list: &str, per_minute: u32, capacity: u32, min_key: u32) -> Result<Self> {
        if per_minute == 0 || capacity == 0 {
            anyhow::bail!("REPOBEATS_API_RATE_LIMIT and REPOBEATS_API_QUEUE must be at least 1");
        }
        let mut users: Vec<User> = Vec::new();
        for (index, entry) in list.split(',').map(str::trim).enumerate() {
            if entry.is_empty() {
                continue;
            }
            // The entry is not printed: it may be a key.
            let number = index + 1;
            let Some((name, key)) = entry.split_once(':') else {
                anyhow::bail!("REPOBEATS_API_KEYS: entry {number} is not name:key");
            };
            let (name, key) = (name.trim(), key.trim());
            if name.is_empty() || key.is_empty() || key.len() < min_key as usize {
                anyhow::bail!(
                    "REPOBEATS_API_KEYS: entry {number} needs a name and a key of at least {min_key} characters (REPOBEATS_API_KEY_MIN)"
                );
            }
            if users
                .iter()
                .any(|user| user.name == name || user.key == key)
            {
                anyhow::bail!("REPOBEATS_API_KEYS: entry {number} repeats a name or a key");
            }
            users.push(User {
                name: name.to_owned(),
                key: key.to_owned(),
                funnel: Funnel::default(),
            });
        }
        Ok(Self {
            users,
            per_minute,
            capacity,
        })
    }

    fn user_of(&self, key: &str) -> Option<&User> {
        // Every byte of every key of the same length is compared, so the time
        // taken does not tell how much of a key was right.
        let same = |other: &str| {
            other.len() == key.len()
                && other
                    .bytes()
                    .zip(key.bytes())
                    .fold(0, |difference, (a, b)| difference | (a ^ b))
                    == 0
        };
        self.users.iter().find(|user| same(&user.key))
    }

    /// The time between two calls coming out of a funnel.
    fn gap(&self) -> Duration {
        Duration::from_secs(60) / self.per_minute
    }
}

fn key_of(request: &Request) -> Option<&str> {
    let headers = request.headers();
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split_once(' '))
        .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
        .map(|(_, key)| key);
    bearer
        .or_else(|| {
            headers
                .get("x-api-key")
                .and_then(|value| value.to_str().ok())
        })
        .map(str::trim)
}

/// Lets an API call through only with a key of the allow list, and in its turn
/// through that user's funnel. Everything else passes untouched.
pub(crate) async fn guard(
    State(access): State<Arc<ApiAccess>>,
    request: Request,
    next: Next,
) -> Response {
    let protected =
        PROTECTED.contains(&request.uri().path()) || request.uri().query().is_some_and(wants_json);
    if !protected {
        return next.run(request).await;
    }
    let Some(user) = key_of(&request).and_then(|key| access.user_of(key)) else {
        let mut response = json_error(StatusCode::UNAUTHORIZED, "a valid API key is needed");
        response
            .headers_mut()
            .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));
        return response;
    };
    let Some((_place, room)) = user.funnel.enter(access.capacity) else {
        let wait = access.gap().as_secs_f64().ceil().max(1.0) as u64;
        let mut response = json_error(
            StatusCode::TOO_MANY_REQUESTS,
            &format!("too many requests, try again in {wait} seconds"),
        );
        response
            .headers_mut()
            .insert(header::RETRY_AFTER, HeaderValue::from(wait));
        return response;
    };
    let _turn = user.funnel.turn(access.gap()).await;
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    // A shared cache must not hand the answer to someone without a key.
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    headers.insert("x-ratelimit-limit", HeaderValue::from(access.per_minute));
    headers.insert("x-ratelimit-remaining", HeaderValue::from(room));
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    const MINE: &str = "owner-key-000000000000000000";
    const THEIRS: &str = "friend-key-00000000000000000";

    fn name_of<'a>(access: &'a ApiAccess, key: &str) -> Option<&'a str> {
        access.user_of(key).map(|user| user.name.as_str())
    }

    #[test]
    fn only_listed_keys_are_users() {
        let access = ApiAccess::new(&format!("me:{MINE}, friend:{THEIRS}"), 60, 20, 24).unwrap();
        assert_eq!(name_of(&access, MINE), Some("me"));
        assert_eq!(name_of(&access, THEIRS), Some("friend"));
        assert_eq!(name_of(&access, "owner-key-000000000000000001"), None);
        assert_eq!(name_of(&access, ""), None);
        assert_eq!(name_of(&ApiAccess::new("", 60, 20, 24).unwrap(), ""), None);
    }

    #[test]
    fn a_wrong_list_or_limit_is_refused() {
        for list in [
            "me".to_owned(),
            "me:short".to_owned(),
            format!(":{MINE}"),
            format!("me:{MINE},me:{THEIRS}"),
            format!("me:{MINE},friend:{MINE}"),
        ] {
            assert!(ApiAccess::new(&list, 60, 20, 24).is_err(), "{list}");
        }
        assert!(ApiAccess::new("", 0, 20, 24).is_err());
        assert!(ApiAccess::new("", 60, 0, 24).is_err());
    }

    #[test]
    fn the_shortest_key_can_be_chosen() {
        assert!(ApiAccess::new("me:abc", 60, 20, 24).is_err());
        assert!(ApiAccess::new("me:abc", 60, 20, 3).is_ok());
        assert!(ApiAccess::new("me:abc", 60, 20, 4).is_err());
        // an empty key is never let in
        assert!(ApiAccess::new("me:", 60, 20, 0).is_err());
    }

    #[test]
    fn a_full_funnel_refuses_until_a_call_leaves() {
        let funnel = Funnel::default();
        let (first, room) = funnel.enter(2).unwrap();
        assert_eq!(room, 1);
        let (_second, room) = funnel.enter(2).unwrap();
        assert_eq!(room, 0);
        assert!(funnel.enter(2).is_none());
        drop(first);
        assert!(funnel.enter(2).is_some());
    }

    #[tokio::test]
    async fn calls_come_out_one_at_a_time_and_apart() {
        let funnel = Funnel::default();
        let gap = Duration::from_millis(30);
        let start = Clock::now();
        let first = funnel.turn(gap).await;
        // the second cannot start while the first is running
        let early = tokio::time::timeout(gap * 2, funnel.turn(gap)).await;
        assert!(early.is_err());
        drop(first);
        drop(funnel.turn(gap).await);
        drop(funnel.turn(gap).await);
        assert!(start.elapsed() >= gap * 3);
    }
}
