//! Beelot as the relying party of passkeys: the host players reach it at, which a passkey is bound to, and the one
//! origin its pages are served from.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use url::Url;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelyingParty {
    pub id: String,
    pub origin: String,
}

impl RelyingParty {
    /// The relying party of `BEELOT_PUBLIC_URL`, such as `https://beelot.fr`; its path is ignored. Browsers send the
    /// origin, and check the id, in lower case.
    pub fn of(public_url: &str) -> Result<RelyingParty, String> {
        let invalid = || format!("Not an absolute http(s) URL: {public_url}");
        let url = Url::parse(public_url).map_err(|_| invalid())?;
        let scheme = url.scheme().to_ascii_lowercase();
        if scheme != "http" && scheme != "https" {
            return Err(invalid());
        }
        let host = url.host_str().ok_or_else(invalid)?.to_ascii_lowercase();
        let origin = match url.port() {
            Some(port) => format!("{scheme}://{host}:{port}"),
            None => format!("{scheme}://{host}"),
        };
        Ok(RelyingParty { id: host, origin })
    }
}

/// The origin an Android app's passkey calls carry: `android:apk-key-hash:` and the SHA-256 fingerprint of the app's
/// signing certificate, in base64url without padding (the form Credential Manager sends). `fingerprint` is the
/// colon-separated form of `BEELOT_ANDROID_CERT_SHA256`; `None` when it is not one.
pub fn android_origin(fingerprint: &str) -> Option<Url> {
    let bytes: Vec<u8> = fingerprint
        .split(':')
        .map(|pair| {
            u8::from_str_radix(pair, 16)
                .ok()
                .filter(|_| pair.len() == 2)
        })
        .collect::<Option<_>>()?;
    if bytes.len() != 32 {
        return None;
    }
    let hash = URL_SAFE_NO_PAD.encode(bytes);
    Url::parse(&format!("android:apk-key-hash:{hash}")).ok()
}

#[cfg(test)]
mod tests {
    //! Tests of the relying party.

    use super::*;

    fn party(id: &str, origin: &str) -> RelyingParty {
        RelyingParty {
            id: id.into(),
            origin: origin.into(),
        }
    }

    #[test]
    fn relying_party_from_public_url() {
        assert_eq!(
            RelyingParty::of("http://localhost:8080"),
            Ok(party("localhost", "http://localhost:8080"))
        );
        assert_eq!(
            RelyingParty::of("https://beelot.fr/"),
            Ok(party("beelot.fr", "https://beelot.fr"))
        );
        assert_eq!(
            RelyingParty::of("https://beelot.fr:443"),
            Ok(party("beelot.fr", "https://beelot.fr"))
        );
        assert_eq!(
            RelyingParty::of("HTTPS://Beelot.FR"),
            Ok(party("beelot.fr", "https://beelot.fr"))
        );
        assert_eq!(
            RelyingParty::of("http://beelot.fr:80/play"),
            Ok(party("beelot.fr", "http://beelot.fr"))
        );
        assert!(RelyingParty::of("beelot.fr").is_err());
        assert!(RelyingParty::of("ftp://beelot.fr").is_err());
    }

    #[test]
    fn android_origin_is_the_apk_key_hash() {
        let zeros = vec!["00"; 32].join(":");
        assert_eq!(
            android_origin(&zeros).map(|url| url.to_string()),
            Some("android:apk-key-hash:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA".into())
        );
        assert_eq!(android_origin("00:00"), None);
        assert_eq!(android_origin(&vec!["zz"; 32].join(":")), None);
    }
}
