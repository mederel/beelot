//! Sign-in through the system browser (ADR-013, US-313) and the session's token in the system keychain (US-315).
//!
//! The browser signs the player in with their passkey on beelot.fr, then sends a one-time code to a loopback address
//! this shell listens on. The shell exchanges the code and its PKCE verifier for a bearer token, which only the
//! keychain keeps: requests to the server are made from here, never from the web view's cookies.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use getrandom::fill;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

/// The server the shell talks to: the address CI gives at build time (`VITE_BEELOT_API_BASE`, ADR-014). The code fixes
/// none, so a build without one cannot reach a server: every command that needs it says so.
pub const SERVER: &str = match option_env!("VITE_BEELOT_API_BASE") {
    Some(url) => url,
    None => "",
};

/// The server's address, or the reason no call can be made.
fn server() -> Result<&'static str, String> {
    if SERVER.is_empty() {
        return Err("no-server".to_owned());
    }
    Ok(SERVER)
}

/// An HTTP client for the server that never follows a redirect: the session's token is sent only to the address above,
/// and a redirect to another host would carry it there.
fn client() -> reqwest::Client {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap_or_default()
}
const KEYCHAIN_SERVICE: &str = "fr.beelot.app";
const KEYCHAIN_USER: &str = "session";
/// How long the shell waits for the browser to send the code back.
const WAIT: Duration = Duration::from_secs(300);

/// A random string of 256 bits, base64url: the PKCE verifier, and the state of one sign-in.
pub fn random_string() -> String {
    let mut bytes = [0u8; 32];
    fill(&mut bytes).expect("the operating system's random generator");
    URL_SAFE_NO_PAD.encode(bytes)
}

/// The S256 challenge of a verifier.
pub fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

/// The address the browser opens: the server's authorize route with the loopback redirect, the challenge and the state.
pub fn authorize_url(server: &str, redirect: &str, challenge: &str, state: &str) -> String {
    let mut url =
        url::Url::parse(&format!("{server}/api/app/authorize")).expect("a valid server address");
    url.query_pairs_mut()
        .append_pair("redirect_uri", redirect)
        .append_pair("state", state)
        .append_pair("code_challenge", challenge)
        .append_pair("code_challenge_method", "S256");
    url.to_string()
}

/// The code of a callback request's target (`/callback?code=…&state=…`), when its state is the one this sign-in sent.
pub fn callback_code(target: &str, state: &str) -> Option<String> {
    let url = url::Url::parse(&format!("http://127.0.0.1{target}")).ok()?;
    if url.path() != "/callback" {
        return None;
    }
    let query: HashMap<String, String> = url.query_pairs().into_owned().collect();
    if query.get("state").map(String::as_str) != Some(state) {
        return None;
    }
    query.get("code").cloned()
}

/// The target of a request's first line, such as `/callback?code=…`.
fn request_target(head: &str) -> Option<&str> {
    let mut parts = head.lines().next()?.split_whitespace();
    (parts.next()? == "GET").then(|| parts.next()).flatten()
}

fn answer(stream: &mut std::net::TcpStream, status: &str, text: &str) {
    let body = format!("<!doctype html><meta charset=utf-8><title>Beelot</title><p>{text}</p>");
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let _ = stream.write_all(response.as_bytes());
}

/// Waits for the browser to send the code of this sign-in to the listener. Other requests are answered and ignored.
fn receive(listener: TcpListener, state: &str) -> Result<String, String> {
    listener
        .set_nonblocking(true)
        .map_err(|_| "The sign-in could not start.".to_owned())?;
    let started = Instant::now();
    loop {
        match listener.accept() {
            Ok((mut stream, _)) => {
                let _ = stream.set_nonblocking(false);
                let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
                let mut buffer = [0u8; 4096];
                let read = stream.read(&mut buffer).unwrap_or(0);
                let head = String::from_utf8_lossy(&buffer[..read]).into_owned();
                match request_target(&head).and_then(|target| callback_code(target, state)) {
                    Some(code) => {
                        answer(
                            &mut stream,
                            "200 OK",
                            "You are signed in. You can close this window and go back to Beelot.",
                        );
                        return Ok(code);
                    }
                    None => answer(&mut stream, "404 Not Found", "Nothing to see here."),
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                if started.elapsed() > WAIT {
                    return Err("The sign-in took too long. Please try again.".to_owned());
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(_) => return Err("The sign-in could not finish.".to_owned()),
        }
    }
}

#[derive(Serialize)]
struct Exchange<'a> {
    code: &'a str,
    verifier: &'a str,
    redirect_uri: &'a str,
}

#[derive(Deserialize)]
struct Issued {
    token: String,
}

/// The one-time code and its verifier for the bearer token the server issues.
async fn exchange(code: &str, verifier: &str, redirect: &str) -> Result<String, String> {
    let response = client()
        .post(format!("{}/api/app/token", server()?))
        .json(&Exchange {
            code,
            verifier,
            redirect_uri: redirect,
        })
        .send()
        .await
        .map_err(|_| "Beelot could not be reached.".to_owned())?;
    if !response.status().is_success() {
        return Err("The sign-in was refused. Please try again.".to_owned());
    }
    let issued: Issued = response
        .json()
        .await
        .map_err(|_| "The sign-in could not finish.".to_owned())?;
    Ok(issued.token)
}

fn entry() -> Result<keyring::Entry, String> {
    keyring::Entry::new(KEYCHAIN_SERVICE, KEYCHAIN_USER)
        .map_err(|_| "The system keychain is not available.".to_owned())
}

/// The session's token, from the system keychain.
pub fn load_token() -> Option<String> {
    entry().ok()?.get_password().ok()
}

fn store_token(token: &str) -> Result<(), String> {
    entry()?
        .set_password(token)
        .map_err(|_| "The token could not be kept in the system keychain.".to_owned())
}

fn clear_token() -> Result<(), String> {
    match entry()?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(_) => Err("The token could not be removed from the system keychain.".to_owned()),
    }
}

/// Signs the player in through the system browser and keeps the token in the keychain.
#[tauri::command]
pub async fn sign_in_with_browser(app: AppHandle) -> Result<(), String> {
    server()?;
    let verifier = random_string();
    let state = random_string();
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|_| "This device cannot listen for the sign-in.".to_owned())?;
    let port = listener
        .local_addr()
        .map_err(|_| "This device cannot listen for the sign-in.".to_owned())?
        .port();
    let redirect = format!("http://127.0.0.1:{port}/callback");
    app.opener()
        .open_url(
            authorize_url(server()?, &redirect, &challenge(&verifier), &state),
            None::<String>,
        )
        .map_err(|_| "The browser could not be opened.".to_owned())?;
    let code = tauri::async_runtime::spawn_blocking(move || receive(listener, &state))
        .await
        .map_err(|_| "The sign-in could not finish.".to_owned())??;
    let token = exchange(&code, &verifier, &redirect).await?;
    store_token(&token)
}

/// Whether this device holds a session.
#[tauri::command]
pub fn has_session() -> bool {
    load_token().is_some()
}

/// Ends the session on the server, then removes the token from the keychain. A server that cannot be reached keeps the
/// token, so that signing out can be tried again; a token the server no longer knows is removed.
#[tauri::command]
pub async fn sign_out() -> Result<(), String> {
    let Some(token) = load_token() else {
        return Ok(());
    };
    let server = server()?;
    let response = client()
        .delete(format!("{server}/api/app/session"))
        .bearer_auth(&token)
        .send()
        .await
        .map_err(|_| "Beelot could not be reached. Try signing out again.".to_owned())?;
    let status = response.status();
    if !status.is_success() && status != reqwest::StatusCode::UNAUTHORIZED {
        return Err("The sign-out was refused. Try again.".to_owned());
    }
    clear_token()
}

#[cfg(test)]
mod tests {
    //! Tests of the sign-in's pure parts: the PKCE challenge, the address, and the callback's state check.

    use super::*;

    #[test]
    fn the_challenge_of_rfc_7636_appendix_b() {
        assert_eq!(
            challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
    }

    #[test]
    fn a_random_string_is_long_and_unique() {
        let (a, b) = (random_string(), random_string());
        assert_eq!(a.len(), 43);
        assert_ne!(a, b);
    }

    #[test]
    fn the_authorize_address_names_the_redirect_the_challenge_and_the_state() {
        let url = authorize_url(
            "https://beelot.test",
            "http://127.0.0.1:5000/callback",
            "CHAL",
            "st",
        );
        let parsed = url::Url::parse(&url).unwrap();
        assert_eq!(parsed.path(), "/api/app/authorize");
        let query: HashMap<String, String> = parsed.query_pairs().into_owned().collect();
        assert_eq!(query["redirect_uri"], "http://127.0.0.1:5000/callback");
        assert_eq!(query["code_challenge"], "CHAL");
        assert_eq!(query["code_challenge_method"], "S256");
        assert_eq!(query["state"], "st");
    }

    #[test]
    fn only_a_callback_with_this_sign_ins_state_gives_a_code() {
        assert_eq!(
            callback_code("/callback?code=abc&state=st", "st").as_deref(),
            Some("abc")
        );
        assert_eq!(
            callback_code("/callback?code=abc&state=other", "st"),
            None,
            "another sign-in's state"
        );
        assert_eq!(callback_code("/callback?code=abc", "st"), None, "no state");
        assert_eq!(
            callback_code("/favicon.ico?code=abc&state=st", "st"),
            None,
            "another path"
        );
    }

    #[test]
    fn a_request_line_gives_its_target() {
        assert_eq!(
            request_target("GET /callback?x=1 HTTP/1.1\r\nHost: x\r\n"),
            Some("/callback?x=1")
        );
        assert_eq!(request_target("POST /callback HTTP/1.1\r\n"), None);
    }
}

/// The server's answer to a call made with this device's session: its status and its JSON text.
#[derive(serde::Serialize)]
pub struct ServerAnswer {
    status: u16,
    body: String,
}

/// A call to the server with this device's session. The token stays here, never in the screens. Only a path under
/// `/api/` on the build's server is called, and only while there is a session: the screens ask `has_session` first. The
/// app's version goes with it, so an app too old for the server gets its `426` answer.
#[tauri::command]
pub async fn server_request(
    app: AppHandle,
    method: String,
    path: String,
    body: Option<String>,
) -> Result<ServerAnswer, String> {
    let server = server()?;
    let token = load_token().ok_or_else(|| "no-session".to_owned())?;
    if !path.starts_with("/api/") || path.contains("..") || path.contains('\\') {
        return Err("not-an-api-path".to_owned());
    }
    let method =
        reqwest::Method::from_bytes(method.as_bytes()).map_err(|_| "bad-method".to_owned())?;
    let mut request = client()
        .request(method, format!("{server}{path}"))
        .bearer_auth(token)
        .header(APP_VERSION_HEADER, app.package_info().version.to_string());
    if let Some(body) = body {
        request = request
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .body(body);
    }
    let response = request.send().await.map_err(|_| "offline".to_owned())?;
    let status = response.status().as_u16();
    let body = response.text().await.map_err(|_| "offline".to_owned())?;
    Ok(ServerAnswer { status, body })
}

/// The header that tells the server which version of the app is calling (US-317, the same name as the web build uses).
const APP_VERSION_HEADER: &str = "X-Beelot-App-Version";

/// Opens a page of the website in the browser: the account's sign-up needs its passkey there.
#[tauri::command]
pub fn open_site(app: AppHandle, path: String) -> Result<(), String> {
    let server = server()?;
    if !path.starts_with('/') || path.starts_with("//") || path.contains("..") {
        return Err("not-a-site-path".to_owned());
    }
    app.opener()
        .open_url(format!("{server}{path}"), None::<String>)
        .map_err(|_| "The browser could not be opened.".to_owned())
}
