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

/// The loopback address with the one-time code and the app's state as query parameters.
pub fn redirect_url(redirect: &str, code: &str, state: &str) -> String {
    let mut url = Url::parse(redirect).expect("a redirect address checked by loopback_redirect");
    url.query_pairs_mut()
        .append_pair("code", code)
        .append_pair("state", state);
    url.to_string()
}

/// How long a device link waits for its approval (US-314).
pub const LINK_KEPT_FOR: Duration = Duration::from_secs(300);
/// The characters of a device link's code: 31 with no look-alikes (no 0, O, 1, I, L).
const LINK_ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";

/// A new device link's code, eight characters: about 40 bits, shown as two groups of four. A byte past the last multiple
/// of the alphabet's length is drawn again, so that every character has the same chance.
pub fn link_code() -> String {
    let alphabet = LINK_ALPHABET.len();
    let mut code = Vec::with_capacity(8);
    while code.len() < 8 {
        let mut bytes = [0u8; 16];
        getrandom::fill(&mut bytes).expect("the operating system's random generator");
        for byte in bytes {
            if code.len() < 8 && usize::from(byte) < alphabet * (256 / alphabet) {
                code.push(LINK_ALPHABET[usize::from(byte) % alphabet]);
            }
        }
    }
    let code = String::from_utf8(code).expect("ASCII letters and digits");
    format!("{}-{}", &code[..4], &code[4..])
}

/// A code as typed: case, dashes and spaces aside, eight characters of the alphabet. The canonical form has no dash.
pub fn canonical_link_code(typed: &str) -> Option<String> {
    let code: String = typed
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    (code.len() == 8 && code.bytes().all(|byte| LINK_ALPHABET.contains(&byte))).then_some(code)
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

/// A sign-in an app started in its browser, kept while the browser signs in (keyed by the `BEELOT_APP` cookie).
pub struct AppRequest {
    challenge: String,
    redirect: String,
    state: String,
    expires: OffsetDateTime,
}

impl AppRequest {
    /// An app's request as the browser route checked it; `expires` is set when the request is kept.
    pub fn new(challenge: &str, redirect: &str, state: &str) -> Self {
        Self {
            challenge: challenge.to_owned(),
            redirect: redirect.to_owned(),
            state: state.to_owned(),
            expires: OffsetDateTime::UNIX_EPOCH,
        }
    }
}

/// The codes and the requests in flight. Kept in memory like the passkey ceremonies, so a code is good on the server that
/// issued it.
pub struct Handoffs {
    codes: DashMap<String, Handoff>,
    requests: DashMap<String, AppRequest>,
    clock: Arc<dyn Clock>,
}

impl Handoffs {
    pub fn new(clock: Arc<dyn Clock>) -> Self {
        Self {
            codes: DashMap::new(),
            requests: DashMap::new(),
            clock,
        }
    }

    /// Keeps an app's sign-in request for [`CODE_KEPT_FOR`], and returns the id its cookie carries.
    pub fn keep_request(&self, request: AppRequest) -> Option<String> {
        let now = self.clock.now();
        if self.requests.len() >= MAX_CODES {
            self.requests.retain(|_, request| request.expires > now);
        }
        if self.requests.len() >= MAX_CODES {
            return None;
        }
        let mut bytes = [0u8; 24];
        getrandom::fill(&mut bytes).expect("the operating system's random generator");
        let id = URL_SAFE_NO_PAD.encode(bytes);
        self.requests.insert(
            id.clone(),
            AppRequest {
                expires: now + CODE_KEPT_FOR,
                ..request
            },
        );
        Some(id)
    }

    /// The app's request of that id, taken out: it answers once. None once it has expired.
    pub fn take_request(&self, id: &str) -> Option<AppRequest> {
        let (_, request) = self.requests.remove(id)?;
        (request.expires > self.clock.now()).then_some(request)
    }

    /// The loopback address the browser is sent to after the account signed in for the app's request: a new one-time
    /// code in it, bound to the request's challenge and redirect address. None when the code store is full.
    pub fn complete(&self, account: Uuid, request: &AppRequest) -> Option<String> {
        let code = self.issue(account, &request.challenge, &request.redirect)?;
        Some(redirect_url(&request.redirect, &code, &request.state))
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
    fn the_redirect_carries_the_code_and_the_state() {
        assert_eq!(
            redirect_url("http://127.0.0.1:53682/callback", "c0de", "s t"),
            "http://127.0.0.1:53682/callback?code=c0de&state=s+t"
        );
    }

    #[test]
    fn a_request_is_answered_once_and_only_in_time() {
        let clock = Arc::new(crate::clock::FakeClock::new(OffsetDateTime::UNIX_EPOCH));
        let handoffs = Handoffs::new(clock.clone());
        let challenge = challenge_of(&"a".repeat(43));
        let request = AppRequest::new(&challenge, "http://127.0.0.1:8080/callback", "st");
        let id = handoffs.keep_request(request).expect("room for a request");
        assert!(
            handoffs.take_request("no such request").is_none(),
            "a browser without the app's cookie takes nothing"
        );
        assert!(handoffs.take_request(&id).is_some());
        assert!(handoffs.take_request(&id).is_none(), "answered once");

        let request = AppRequest::new(&challenge, "http://127.0.0.1:8080/callback", "st");
        let id = handoffs.keep_request(request).expect("room for a request");
        clock.advance(time::Duration::seconds(61));
        assert!(handoffs.take_request(&id).is_none(), "expired");
    }

    #[test]
    fn a_link_code_is_eight_characters_and_reads_back_as_typed() {
        let code = link_code();
        assert_eq!(code.len(), 9);
        assert_eq!(&code[4..5], "-");
        let typed = code.to_ascii_lowercase();
        assert_eq!(
            canonical_link_code(&typed).as_deref(),
            Some(code.replace('-', "").as_str())
        );
        assert!(
            canonical_link_code("ABCD-EFG0").is_none(),
            "0 is not in the alphabet"
        );
        assert!(canonical_link_code("ABCD-EF").is_none(), "too short");
    }

    #[test]
    fn challenges_are_43_url_safe_characters() {
        assert!(valid_challenge(&challenge_of(&"a".repeat(43))));
        assert!(!valid_challenge("too short"));
        assert!(!valid_challenge(&"+".repeat(43)));
    }
}
