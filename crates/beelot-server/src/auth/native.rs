//! Sign-in for the installed apps (ADR-013, US-313 to US-315): the rules that do not touch the database.
//!
//! An app without a passkey API signs in through the system browser. The app names a loopback redirect address
//! (`http://127.0.0.1:<port>/callback` or `http://[::1]:<port>/callback`) and a PKCE challenge. After the browser's
//! passkey sign-in, the server gives the browser a one-time code to hand to that address, and the app exchanges the code
//! and its PKCE verifier for a bearer token. The token is the session token of the usual `session` table, so signing out
//! or expiry works as it does for browsers.

use std::sync::Arc;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use dashmap::DashMap;
use sha2::{Digest, Sha256};
use time::OffsetDateTime;
use url::Url;
use uuid::Uuid;

use crate::auth::csrf;
use crate::clock::Clock;

/// A hand-off code lives this long and is used once, whatever the answer.
pub const CODE_KEPT_FOR: Duration = Duration::from_secs(60);
/// Codes in flight kept at most, whatever their age.
const MAX_CODES: usize = 10_000;

/// Checks a loopback redirect address: http, `127.0.0.1` or `[::1]`, an explicit port, and the path `/callback` with
/// no query, fragment or user name. The port is free, so an app can pick one that is free on the device.
pub fn loopback_redirect(uri: &str) -> Option<Url> {
    let url = Url::parse(uri).ok()?;
    let loopback = matches!(url.host_str(), Some("127.0.0.1") | Some("[::1]"));
    let plain = url.scheme() == "http"
        && loopback
        && url.port().is_some()
        && url.path() == "/callback"
        && url.query().is_none()
        && url.fragment().is_none()
        && url.username().is_empty()
        && url.password().is_none();
    plain.then_some(url)
}

/// A PKCE verifier as RFC 7636 writes it: 43 to 128 unreserved characters.
pub fn valid_verifier(verifier: &str) -> bool {
    (43..=128).contains(&verifier.len())
        && verifier
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-._~".contains(&byte))
}

/// The S256 challenge of a verifier: base64url without padding of its SHA-256.
pub fn challenge_of(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// Whether the verifier is the one the challenge was made from. Only S256 is accepted; `plain` is refused.
pub fn pkce_matches(verifier: &str, challenge: &str) -> bool {
    valid_verifier(verifier) && csrf::equal(challenge_of(verifier).as_bytes(), challenge.as_bytes())
}

/// A valid S256 challenge: 43 base64url characters, the length of a SHA-256 digest.
pub fn valid_challenge(challenge: &str) -> bool {
    challenge.len() == 43
        && challenge
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
}

/// The bearer token of a request's `Authorization` header, if it has one.
pub fn bearer(authorization: Option<&str>) -> Option<&str> {
    let value = authorization?.trim();
    let (scheme, token) = value.split_once(' ')?;
    let token = token.trim();
    (scheme.eq_ignore_ascii_case("bearer") && !token.is_empty()).then_some(token)
}

/// A code handed to the app's loopback address, held until the app redeems it.
struct Handoff {
    account: Uuid,
    challenge: String,
    redirect: String,
    expires: OffsetDateTime,
}

/// The codes in flight. Kept in memory like the passkey ceremonies, so a code is good on the server that issued it.
pub struct Handoffs {
    codes: DashMap<String, Handoff>,
    clock: Arc<dyn Clock>,
}

impl Handoffs {
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        Self {
            codes: DashMap::new(),
            clock,
        }
    }

    /// A new one-time code for the account, bound to the challenge and redirect address of its request.
    pub fn issue(&self, account: Uuid, challenge: &str, redirect: &str) -> Option<String> {
        let now = self.clock.now();
        if self.codes.len() >= MAX_CODES {
            self.codes.retain(|_, handoff| handoff.expires > now);
        }
        if self.codes.len() >= MAX_CODES {
            return None;
        }
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).expect("the operating system's random generator");
        let code = URL_SAFE_NO_PAD.encode(bytes);
        self.codes.insert(
            code.clone(),
            Handoff {
                account,
                challenge: challenge.to_owned(),
                redirect: redirect.to_owned(),
                expires: now + CODE_KEPT_FOR,
            },
        );
        Some(code)
    }

    /// Takes the code out, whatever happens next: it is redeemed once. The account is returned only when the code has
    /// not expired, the redirect address is the one it was issued for, and the verifier matches its challenge.
    pub fn redeem(&self, code: &str, verifier: &str, redirect: &str) -> Option<Uuid> {
        let (_, handoff) = self.codes.remove(code)?;
        let fresh = handoff.expires > self.clock.now();
        let same_redirect = csrf::equal(handoff.redirect.as_bytes(), redirect.as_bytes());
        (fresh && same_redirect && pkce_matches(verifier, &handoff.challenge))
            .then_some(handoff.account)
    }
}

#[cfg(test)]
mod tests {
    //! Tests of the hand-off rules.

    use super::*;

    #[test]
    fn only_loopback_callbacks_with_a_port_are_accepted() {
        assert!(loopback_redirect("http://127.0.0.1:53682/callback").is_some());
        assert!(loopback_redirect("http://[::1]:8080/callback").is_some());
        assert!(
            loopback_redirect("http://127.0.0.1/callback").is_none(),
            "no port"
        );
        assert!(
            loopback_redirect("https://127.0.0.1:443/callback").is_none(),
            "https"
        );
        assert!(
            loopback_redirect("http://localhost:8080/callback").is_none(),
            "a name"
        );
        assert!(loopback_redirect("http://example.com:8080/callback").is_none());
        assert!(
            loopback_redirect("http://127.0.0.1:8080/other").is_none(),
            "path"
        );
        assert!(
            loopback_redirect("http://127.0.0.1:8080/callback?x=1").is_none(),
            "query"
        );
        assert!(
            loopback_redirect("http://127.0.0.1:8080/callback#x").is_none(),
            "fragment"
        );
        assert!(
            loopback_redirect("http://u@127.0.0.1:8080/callback").is_none(),
            "user"
        );
    }

    #[test]
    fn pkce_accepts_only_the_verifier_of_the_challenge() {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let challenge = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
        assert!(pkce_matches(verifier, challenge), "RFC 7636 appendix B");
        assert!(!pkce_matches(&format!("{verifier}x"), challenge));
        assert!(
            !pkce_matches("short", challenge),
            "shorter than 43 characters"
        );
        assert!(!pkce_matches(verifier, "plain"), "not S256");
    }

    #[test]
    fn bearer_is_read_from_the_authorization_header_only() {
        assert_eq!(bearer(Some("Bearer abc")), Some("abc"));
        assert_eq!(bearer(Some("bearer   abc  ")), Some("abc"));
        assert_eq!(bearer(Some("Basic abc")), None);
        assert_eq!(bearer(Some("Bearer ")), None);
        assert_eq!(bearer(None), None);
    }

    #[test]
    fn challenges_are_43_url_safe_characters() {
        assert!(valid_challenge(&challenge_of(&"a".repeat(43))));
        assert!(!valid_challenge("too short"));
        assert!(!valid_challenge(&"+".repeat(43)));
    }
}
