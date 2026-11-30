//! The staff family's door: no body byte is read for a caller with no token or a bad one, and a
//! body's size is judged from its headers before it is read, after the token.
use super::{before_body, BODY_MAX};
use crate::auth::Claims;
use crate::edge::site::{Site, T0};

const GLUE: &str = "/api/staff/orders/glue";

fn staff(site: &Site, exp: i64) -> String {
    site.sign(&Claims::Staff {
        sub: "u1".into(),
        active_location_id: "v1".into(),
        jti: "s1".into(),
        caps: String::new(),
        iat: T0,
        exp,
    })
}
/// The gate's answer for `method path` with these headers, as (status, reason).
fn ask(site: &Site, method: &str, path: &str, headers: &[(&str, String)]) -> Option<(u16, &'static str)> {
    let get = |name: &str| {
        headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.clone())
    };
    before_body(method, path, get, &site.env(), T0)
}
fn bearer(t: &str) -> (&'static str, String) {
    ("authorization", format!("Bearer {t}"))
}
fn length(n: usize) -> (&'static str, String) {
    ("content-length", n.to_string())
}

#[test]
fn no_token_is_401_before_the_body_whatever_its_size() {
    let site = Site::new();
    assert_eq!(ask(&site, "POST", GLUE, &[length(10)]).map(|r| r.0), Some(401));
    assert_eq!(ask(&site, "POST", GLUE, &[length(BODY_MAX + 1)]).map(|r| r.0), Some(401), "not 413");
    assert_eq!(ask(&site, "POST", "/api/staff/stock/glue", &[]).map(|r| r.0), Some(401));
}

#[test]
fn a_bad_or_expired_token_is_401() {
    let site = Site::new();
    for t in ["x.y.z", "garbage", &staff(&site, T0 - 1)] {
        let r = ask(&site, "POST", GLUE, &[bearer(t), length(BODY_MAX + 1)]);
        assert_eq!(r.map(|r| r.0), Some(401), "{t}");
    }
    // A good token with one character of its signature changed.
    let good = staff(&site, T0 + 60_000);
    let last = good.chars().last().expect("a signature");
    let forged = format!("{}{}", &good[..good.len() - 1], if last == 'A' { 'B' } else { 'A' });
    assert_eq!(ask(&site, "POST", GLUE, &[bearer(&forged), length(5)]).map(|r| r.0), Some(401), "signature");
    assert_eq!(ask(&site, "POST", GLUE, &[bearer(&good), length(5)]), None, "the same token, unchanged");
}

#[test]
fn a_verified_token_then_has_its_body_judged_by_its_headers() {
    let site = Site::new();
    let t = staff(&site, T0 + 60_000);
    assert_eq!(ask(&site, "POST", GLUE, &[bearer(&t), length(10)]), None, "read it");
    assert_eq!(ask(&site, "POST", GLUE, &[bearer(&t), length(BODY_MAX)]), None, "at the cap");
    assert_eq!(ask(&site, "POST", GLUE, &[bearer(&t), length(BODY_MAX + 1)]).map(|r| r.0), Some(413));
    assert_eq!(ask(&site, "POST", GLUE, &[bearer(&t)]).map(|r| r.0), Some(411), "no length");
    let te = ("transfer-encoding", "chunked".to_string());
    assert_eq!(ask(&site, "POST", GLUE, &[bearer(&t), te, length(10)]).map(|r| r.0), Some(400));
    let twice = ("content-length", "10, 10".to_string());
    assert_eq!(ask(&site, "POST", GLUE, &[bearer(&t), twice]).map(|r| r.0), Some(400), "repeated length");
    let word = ("content-length", "ten".to_string());
    assert_eq!(ask(&site, "POST", GLUE, &[bearer(&t), word]).map(|r| r.0), Some(400));
}

#[test]
fn an_owner_api_key_is_left_to_the_handler_that_checks_it_in_full() {
    let site = Site::new();
    let key = "dowiz_0123456789abcdef";
    assert_eq!(ask(&site, "POST", GLUE, &[bearer(key), length(10)]), None);
    assert_eq!(ask(&site, "POST", GLUE, &[bearer(key), length(BODY_MAX + 1)]).map(|r| r.0), Some(413));
}

#[test]
fn every_staff_write_is_behind_it_and_the_credential_routes_and_reads_are_not() {
    let site = Site::new();
    for p in ["/api/staff/orders/o1/pay", "/api/staff/till/close", "/api/staff/mcp/keys", "/api/staff/assist"] {
        assert_eq!(ask(&site, "POST", p, &[length(2)]).map(|r| r.0), Some(401), "{p}");
    }
    for p in ["/api/staff/login", "/api/staff/claim", "/api/staff/password", "/api/staff/refresh"] {
        assert_eq!(ask(&site, "POST", p, &[length(2)]), None, "{p} carries its credential in the body");
    }
    assert_eq!(ask(&site, "GET", "/api/staff/kitchen", &[]), None, "a read has no body");
    assert_eq!(ask(&site, "POST", "/api/orders", &[length(2)]), None, "not this family");
}
