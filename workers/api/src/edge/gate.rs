//! THE STAFF FAMILY'S DOOR, BEFORE ANY BODY BYTE IS READ.
//!
//! Every route runs through `edge::run`, whose `Call::from_worker` reads the whole body before the
//! handler, and the staff handlers authenticate from a venue they read out of that body. So a caller
//! with no token could make the Worker read any number of bytes. `route` asks this first, for every
//! write under `/api/staff/` except the four that carry their credential in the body:
//!
//!   - no bearer token, or one that does not verify (signature, expiry: `auth::verify`, no IO) -> 401.
//!     An owner API key (`dowiz_...`) passes on its shape: the handler checks it in full, as before;
//!   - then the body, from its headers alone: `Transfer-Encoding`, or a `Content-Length` that is
//!     repeated or not a number -> 400; a write with no `Content-Length` -> 411; past `BODY_MAX` -> 413.
//!
//! The token is judged before the size, so a large body with no token is 401, never 413. The
//! handler's own check (the session row, the live membership, the venue's capabilities) is unchanged.
use super::Env;

/// The most a staff write may carry: a glue tail is at most 400 lines of 400 bytes (160 KB).
pub const BODY_MAX: usize = 1 << 20;

/// The staff routes that carry their credential in the body (a password, a claim code, a refresh).
const OPEN: [&str; 4] = ["/api/staff/login", "/api/staff/claim", "/api/staff/password", "/api/staff/refresh"];

/// What the edge answers before reading the body of `method path`, or `None` to read it.
pub fn before_body(
    method: &str,
    path: &str,
    header: impl Fn(&str) -> Option<String>,
    env: &Env,
    now_ms: i64,
) -> Option<(u16, &'static str)> {
    let write = !matches!(method, "GET" | "HEAD" | "OPTIONS");
    if !write || !path.starts_with("/api/staff/") || OPEN.contains(&path) {
        return None;
    }
    let token = header("authorization").and_then(|v| {
        let t = v.strip_prefix("Bearer ").or_else(|| v.strip_prefix("bearer "))?;
        (!t.is_empty()).then(|| t.to_string())
    });
    let known = match token {
        Some(t) if t.starts_with("dowiz_") => true,
        Some(t) => crate::auth::verify(env, &t, now_ms).is_ok(),
        None => false,
    };
    if !known {
        return Some((401, "sign in: a staff write needs a valid token"));
    }
    if header("transfer-encoding").is_some() {
        return Some((400, "a staff write carries a Content-Length, not a Transfer-Encoding"));
    }
    let Some(len) = header("content-length") else {
        return Some((411, "a staff write carries a Content-Length"));
    };
    match len.trim().parse::<usize>() {
        Err(_) => Some((400, "Content-Length is one number")),
        Ok(n) if n > BODY_MAX => Some((413, "the body is larger than a staff write")),
        Ok(_) => None,
    }
}

#[cfg(test)]
#[path = "gate/tests.rs"]
mod tests;
