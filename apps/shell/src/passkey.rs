//! Passkeys on Windows (US-312, ADR-013): the Windows WebAuthn API, with Windows Hello or a security key, called with the
//! server's options. The shell answers in the JSON the server's passkey routes read. The conversions are plain code and
//! are tested on every platform; the calls into `webauthn.dll` exist only on Windows.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde_json::{json, Value};

/// The site the passkeys belong to: the server the app was built for, its host and its https origin (`build.rs`, ADR-014).
pub const RP_ID: &str = env!("BEELOT_APP_RP_ID");
pub const ORIGIN: &str = env!("BEELOT_APP_ORIGIN");
const RP_NAME: &str = "Beelot";
/// The ES256 and RS256 algorithms, the ones the server asks for.
const DEFAULT_ALGORITHMS: [i32; 2] = [-7, -257];

/// A sign-up's request: what the API needs to make the passkey.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateRequest {
    pub user_id: Vec<u8>,
    pub user_name: String,
    pub display_name: String,
    pub algorithms: Vec<i32>,
    pub client_data_json: Vec<u8>,
}

/// A sign-in's request: the credentials it may use (none for a discoverable passkey) and its client data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GetRequest {
    pub allow: Vec<Vec<u8>>,
    pub client_data_json: Vec<u8>,
}

fn encode(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

fn decode(text: &str) -> Result<Vec<u8>, String> {
    URL_SAFE_NO_PAD
        .decode(text.trim_end_matches('='))
        .map_err(|error| format!("not base64url: {error}"))
}

/// The `publicKey` object of the options the server sent, as webauthn-rs writes it.
fn public_key(options: &str) -> Result<Value, String> {
    let value: Value =
        serde_json::from_str(options).map_err(|error| format!("options: {error}"))?;
    value
        .get("publicKey")
        .cloned()
        .ok_or_else(|| "the options have no publicKey".to_string())
}

/// The client data the browser would have built: the ceremony's type, the server's challenge and the origin.
fn client_data(kind: &str, challenge: &str) -> Vec<u8> {
    json!({ "type": kind, "challenge": challenge, "origin": ORIGIN, "crossOrigin": false })
        .to_string()
        .into_bytes()
}

/// The sign-up options, read as the server writes them.
pub fn parse_create(options: &str) -> Result<CreateRequest, String> {
    let key = public_key(options)?;
    let challenge = key["challenge"]
        .as_str()
        .ok_or("the options have no challenge")?;
    let user = &key["user"];
    let user_id = decode(user["id"].as_str().ok_or("the options have no user id")?)?;
    let algorithms: Vec<i32> = key["pubKeyCredParams"]
        .as_array()
        .map(|params| {
            params
                .iter()
                .filter_map(|param| {
                    param["alg"]
                        .as_i64()
                        .and_then(|alg| i32::try_from(alg).ok())
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(CreateRequest {
        user_id,
        user_name: user["name"].as_str().unwrap_or_default().to_string(),
        display_name: user["displayName"].as_str().unwrap_or_default().to_string(),
        algorithms: if algorithms.is_empty() {
            DEFAULT_ALGORITHMS.to_vec()
        } else {
            algorithms
        },
        client_data_json: client_data("webauthn.create", challenge),
    })
}

/// The sign-in options, read as the server writes them.
pub fn parse_get(options: &str) -> Result<GetRequest, String> {
    let key = public_key(options)?;
    let challenge = key["challenge"]
        .as_str()
        .ok_or("the options have no challenge")?;
    let allow = key["allowCredentials"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|credential| credential["id"].as_str().map(decode))
                .collect::<Result<Vec<_>, _>>()
        })
        .transpose()?
        .unwrap_or_default();
    Ok(GetRequest {
        allow,
        client_data_json: client_data("webauthn.get", challenge),
    })
}

/// The answer to a sign-up, in the shape the server reads as a registration credential.
pub fn create_response(
    credential_id: &[u8],
    attestation_object: &[u8],
    client_data_json: &[u8],
) -> String {
    json!({
        "id": encode(credential_id),
        "rawId": encode(credential_id),
        "type": "public-key",
        "response": {
            "attestationObject": encode(attestation_object),
            "clientDataJSON": encode(client_data_json),
        },
        "clientExtensionResults": {},
    })
    .to_string()
}

/// The answer to a sign-in, in the shape the server reads as an assertion.
pub fn get_response(
    credential_id: &[u8],
    authenticator_data: &[u8],
    signature: &[u8],
    user_handle: Option<&[u8]>,
    client_data_json: &[u8],
) -> String {
    json!({
        "id": encode(credential_id),
        "rawId": encode(credential_id),
        "type": "public-key",
        "response": {
            "authenticatorData": encode(authenticator_data),
            "clientDataJSON": encode(client_data_json),
            "signature": encode(signature),
            "userHandle": user_handle.map(encode),
        },
        "clientExtensionResults": {},
    })
    .to_string()
}

#[cfg(windows)]
pub mod native {
    //! The calls into `webauthn.dll`. The API shows its prompt in the window whose handle it is given.

    use std::iter::once;
    use std::ptr::null_mut;
    use std::slice;

    use windows_sys::Win32::Networking::WindowsWebServices::*;

    use super::*;

    /// Wide text, as the API reads it, with its terminating zero.
    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(once(0)).collect()
    }

    /// Whether an HRESULT is a failure.
    fn failed(hresult: i32) -> bool {
        hresult < 0
    }

    /// Makes a passkey for the sign-up `options` and returns the answer for the server.
    pub fn make_credential(hwnd: usize, options: &str) -> Result<String, String> {
        let request = parse_create(options)?;
        let rp_id = wide(RP_ID);
        let rp_name = wide(RP_NAME);
        let user_name = wide(&request.user_name);
        let display_name = wide(&request.display_name);
        let mut user_id = request.user_id.clone();
        let rp = WEBAUTHN_RP_ENTITY_INFORMATION {
            dwVersion: 1,
            pwszId: rp_id.as_ptr(),
            pwszName: rp_name.as_ptr(),
            ..Default::default()
        };
        let user = WEBAUTHN_USER_ENTITY_INFORMATION {
            dwVersion: 1,
            cbId: user_id.len() as u32,
            pbId: user_id.as_mut_ptr(),
            pwszName: user_name.as_ptr(),
            pwszDisplayName: display_name.as_ptr(),
            ..Default::default()
        };
        let mut params: Vec<WEBAUTHN_COSE_CREDENTIAL_PARAMETER> = request
            .algorithms
            .iter()
            .map(|&alg| WEBAUTHN_COSE_CREDENTIAL_PARAMETER {
                dwVersion: 1,
                pwszCredentialType: WEBAUTHN_CREDENTIAL_TYPE_PUBLIC_KEY,
                lAlg: alg,
            })
            .collect();
        let algorithms = WEBAUTHN_COSE_CREDENTIAL_PARAMETERS {
            cCredentialParameters: params.len() as u32,
            pCredentialParameters: params.as_mut_ptr(),
        };
        let mut client = request.client_data_json.clone();
        let client_data = WEBAUTHN_CLIENT_DATA {
            dwVersion: WEBAUTHN_CLIENT_DATA_CURRENT_VERSION,
            cbClientDataJSON: client.len() as u32,
            pbClientDataJSON: client.as_mut_ptr(),
            pwszHashAlgId: WEBAUTHN_HASH_ALGORITHM_SHA_256,
        };
        let options = WEBAUTHN_AUTHENTICATOR_MAKE_CREDENTIAL_OPTIONS {
            dwVersion: WEBAUTHN_AUTHENTICATOR_MAKE_CREDENTIAL_OPTIONS_VERSION_1,
            dwTimeoutMilliseconds: 120_000,
            dwAuthenticatorAttachment: WEBAUTHN_AUTHENTICATOR_ATTACHMENT_ANY,
            bRequireResidentKey: 1,
            dwUserVerificationRequirement: WEBAUTHN_USER_VERIFICATION_REQUIREMENT_REQUIRED,
            dwAttestationConveyancePreference: WEBAUTHN_ATTESTATION_CONVEYANCE_PREFERENCE_NONE,
            ..Default::default()
        };
        let mut attestation: *mut WEBAUTHN_CREDENTIAL_ATTESTATION = null_mut();
        // SAFETY: every pointer names a value that lives until the call returns; the window handle is the app's own.
        let hresult = unsafe {
            WebAuthNAuthenticatorMakeCredential(
                hwnd as _,
                &rp,
                &user,
                &algorithms,
                &client_data,
                &options,
                &mut attestation,
            )
        };
        if failed(hresult) || attestation.is_null() {
            return Err(format!("Windows did not make the passkey ({hresult:#x})"));
        }
        // SAFETY: the call succeeded, so the attestation is valid until it is freed below; its buffers are copied first.
        let response = unsafe {
            let value = &*attestation;
            let id = slice::from_raw_parts(value.pbCredentialId, value.cbCredentialId as usize);
            let object = slice::from_raw_parts(
                value.pbAttestationObject,
                value.cbAttestationObject as usize,
            );
            let answer = create_response(id, object, &request.client_data_json);
            WebAuthNFreeCredentialAttestation(attestation);
            answer
        };
        Ok(response)
    }

    /// Signs in with a passkey for the sign-in `options` and returns the answer for the server.
    pub fn get_assertion(hwnd: usize, options: &str) -> Result<String, String> {
        let request = parse_get(options)?;
        let rp_id = wide(RP_ID);
        let mut ids: Vec<Vec<u8>> = request.allow.clone();
        let mut credentials: Vec<WEBAUTHN_CREDENTIAL> = ids
            .iter_mut()
            .map(|id| WEBAUTHN_CREDENTIAL {
                dwVersion: WEBAUTHN_CREDENTIAL_CURRENT_VERSION,
                cbId: id.len() as u32,
                pbId: id.as_mut_ptr(),
                pwszCredentialType: WEBAUTHN_CREDENTIAL_TYPE_PUBLIC_KEY,
            })
            .collect();
        let mut client = request.client_data_json.clone();
        let client_data = WEBAUTHN_CLIENT_DATA {
            dwVersion: WEBAUTHN_CLIENT_DATA_CURRENT_VERSION,
            cbClientDataJSON: client.len() as u32,
            pbClientDataJSON: client.as_mut_ptr(),
            pwszHashAlgId: WEBAUTHN_HASH_ALGORITHM_SHA_256,
        };
        let options = WEBAUTHN_AUTHENTICATOR_GET_ASSERTION_OPTIONS {
            dwVersion: WEBAUTHN_AUTHENTICATOR_GET_ASSERTION_OPTIONS_VERSION_1,
            dwTimeoutMilliseconds: 120_000,
            CredentialList: WEBAUTHN_CREDENTIALS {
                cCredentials: credentials.len() as u32,
                pCredentials: credentials.as_mut_ptr(),
            },
            dwAuthenticatorAttachment: WEBAUTHN_AUTHENTICATOR_ATTACHMENT_ANY,
            dwUserVerificationRequirement: WEBAUTHN_USER_VERIFICATION_REQUIREMENT_REQUIRED,
            ..Default::default()
        };
        let mut assertion: *mut WEBAUTHN_ASSERTION = null_mut();
        // SAFETY: as for the sign-up: every pointer outlives the call, and the window handle is the app's own.
        let hresult = unsafe {
            WebAuthNAuthenticatorGetAssertion(
                hwnd as _,
                rp_id.as_ptr(),
                &client_data,
                &options,
                &mut assertion,
            )
        };
        if failed(hresult) || assertion.is_null() {
            return Err(format!(
                "Windows did not sign in with a passkey ({hresult:#x})"
            ));
        }
        // SAFETY: the call succeeded, so the assertion is valid until it is freed below; its buffers are copied first.
        let response = unsafe {
            let value = &*assertion;
            let id = slice::from_raw_parts(value.Credential.pbId, value.Credential.cbId as usize);
            let data = slice::from_raw_parts(
                value.pbAuthenticatorData,
                value.cbAuthenticatorData as usize,
            );
            let signature = slice::from_raw_parts(value.pbSignature, value.cbSignature as usize);
            let handle = (value.cbUserId > 0)
                .then(|| slice::from_raw_parts(value.pbUserId, value.cbUserId as usize).to_vec());
            let answer = get_response(
                id,
                data,
                signature,
                handle.as_deref(),
                &request.client_data_json,
            );
            WebAuthNFreeAssertion(assertion);
            answer
        };
        Ok(response)
    }
}

/// Off Windows there is no passkey API, so every call says so.
#[cfg(not(windows))]
pub mod native {
    pub fn make_credential(_hwnd: usize, _options: &str) -> Result<String, String> {
        Err("Passkeys in the app are available on Windows only".into())
    }

    pub fn get_assertion(_hwnd: usize, _options: &str) -> Result<String, String> {
        Err("Passkeys in the app are available on Windows only".into())
    }
}

#[cfg(test)]
mod tests {
    //! The conversions, on any platform.

    use super::*;

    const CREATE: &str = r#"{"publicKey":{"rp":{"name":"Beelot","id":"beelot.fr"},"user":{"id":"AQIDBA","name":"7c1f","displayName":"Ada"},"challenge":"Y2hhbGxlbmdl","pubKeyCredParams":[{"type":"public-key","alg":-7},{"type":"public-key","alg":-257}]}}"#;
    const GET: &str = r#"{"publicKey":{"challenge":"Y2hhbGxlbmdl","rpId":"beelot.fr","allowCredentials":[{"type":"public-key","id":"CQgH"}]}}"#;

    fn client(json: &[u8]) -> Value {
        serde_json::from_slice(json).expect("client data is JSON")
    }

    #[test]
    fn a_sign_up_reads_the_user_and_the_algorithms() {
        let request = parse_create(CREATE).expect("options");
        assert_eq!(request.user_id, vec![1, 2, 3, 4]);
        assert_eq!(request.user_name, "7c1f");
        assert_eq!(request.display_name, "Ada");
        assert_eq!(request.algorithms, vec![-7, -257]);
        let data = client(&request.client_data_json);
        assert_eq!(data["type"], "webauthn.create");
        assert_eq!(data["challenge"], "Y2hhbGxlbmdl");
        assert_eq!(data["origin"], ORIGIN);
    }

    #[test]
    fn a_sign_in_reads_the_allowed_credentials() {
        let request = parse_get(GET).expect("options");
        assert_eq!(request.allow, vec![vec![9, 8, 7]]);
        assert_eq!(client(&request.client_data_json)["type"], "webauthn.get");
    }

    #[test]
    fn options_without_a_public_key_are_refused() {
        assert!(parse_create("{}").is_err());
        assert!(parse_get("not json").is_err());
    }

    #[test]
    fn a_sign_up_answer_has_the_registration_shape() {
        let answer: Value =
            serde_json::from_str(&create_response(&[1, 2], &[3], b"{}")).expect("JSON");
        assert_eq!(answer["id"], "AQI");
        assert_eq!(answer["rawId"], "AQI");
        assert_eq!(answer["type"], "public-key");
        assert_eq!(answer["response"]["attestationObject"], "Aw");
        assert_eq!(answer["response"]["clientDataJSON"], "e30");
    }

    #[test]
    fn a_sign_in_answer_without_a_user_handle_says_null() {
        let answer: Value =
            serde_json::from_str(&get_response(&[1], &[2], &[3], None, b"{}")).expect("JSON");
        assert_eq!(answer["response"]["signature"], "Aw");
        assert!(answer["response"]["userHandle"].is_null());
        let with: Value =
            serde_json::from_str(&get_response(&[1], &[2], &[3], Some(&[4]), b"{}")).expect("JSON");
        assert_eq!(with["response"]["userHandle"], "BA");
    }
}
