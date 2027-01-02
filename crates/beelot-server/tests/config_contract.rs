//! The configuration contract (US-256): the variables the server reads, their kind and their default, must match
//! `tests/contract/config.json`. Run with `UPDATE_CONTRACT=1` to rewrite the file after an intended change, and review the
//! diff: the pull request's title must say what the diff is (see `.github/scripts/contract-diff.mjs`).

use std::path::PathBuf;

use beelot_server::config::Config;
use serde_json::{Map, Value, json};

/// Every variable `Config::from_vars` reads, with the kind of value it takes. The default comes from `Config::default()`.
/// A variable is added here when it is added to `config.rs`: `every_variable_the_config_reads_is_listed` fails otherwise.
fn variables() -> Vec<(&'static str, &'static str, Value)> {
    let defaults = Config::default();
    // An empty text is a variable that is not set: `null`.
    let text = |value: &str| {
        if value.is_empty() {
            Value::Null
        } else {
            json!(value)
        }
    };
    vec![
        ("BEELOT_BIND", "address", json!(defaults.bind.to_string())),
        ("BEELOT_DATABASE_URL", "text", text(&defaults.database_url)),
        (
            "BEELOT_DATABASE_USERNAME",
            "text",
            text(&defaults.database_username),
        ),
        (
            "BEELOT_DATABASE_PASSWORD",
            "text",
            text(&defaults.database_password),
        ),
        ("BEELOT_MUSIC_DIR", "text", Value::Null),
        (
            "BEELOT_MUSIC_SHA256",
            "text",
            json!(beelot_server::music::DEFAULT_SHA256),
        ),
        (
            "BEELOT_MUSIC_URL",
            "url",
            json!(beelot_server::music::DEFAULT_URL),
        ),
        ("BEELOT_PUBLIC_URL", "url", text(&defaults.public_url)),
        (
            "BEELOT_REPOSITORY_URL",
            "text",
            text(&defaults.repository_url),
        ),
        (
            "BEELOT_ANDROID_PACKAGE",
            "text",
            text(&defaults.android_package),
        ),
        ("BEELOT_ANDROID_CERT_SHA256", "list", Value::Null),
        (
            "BEELOT_IP_TOKEN_SECRET",
            "text",
            text(&defaults.ip_token_secret),
        ),
        (
            "BEELOT_DAILY_DEAL_SECRET",
            "text",
            text(&defaults.daily_deal_secret),
        ),
        ("BEELOT_ADMIN_TOKEN", "text", text(&defaults.admin_token)),
        ("BEELOT_APP_MIN_VERSION", "text", Value::Null),
        (
            "BEELOT_PRIVACY_CONTROLLER",
            "text",
            text(&defaults.privacy.controller),
        ),
        (
            "BEELOT_PRIVACY_CONTACT",
            "text",
            text(&defaults.privacy.contact),
        ),
        (
            "BEELOT_HOSTING_PROVIDER",
            "text",
            text(&defaults.privacy.hosting_provider),
        ),
        (
            "BEELOT_HOSTING_DPA",
            "text",
            text(&defaults.privacy.hosting_agreement),
        ),
        (
            "BEELOT_BACKUP_RETENTION_DAYS",
            "text",
            text(&defaults.privacy.backup_retention_days),
        ),
        (
            "BEELOT_TRUST_FORWARDED_HEADERS",
            "flag",
            json!(defaults.trust_forwarded_headers),
        ),
        (
            "BEELOT_BROWSER_TRACES",
            "flag",
            json!(defaults.browser_traces),
        ),
        (
            "BEELOT_PRODUCT_COUNTERS",
            "flag",
            json!(defaults.product_counters),
        ),
        ("BEELOT_BOT_CORES", "number", json!(defaults.bot_cores)),
        // The default is the crate's own `static/` folder, which depends on where it was built.
        (
            "BEELOT_STATIC_DIR",
            "path",
            json!("the crate's static/ folder"),
        ),
    ]
}

fn contract_path() -> PathBuf {
    [
        env!("CARGO_MANIFEST_DIR"),
        "tests",
        "contract",
        "config.json",
    ]
    .iter()
    .collect()
}

#[test]
fn the_configuration_matches_the_contract() {
    let mut map = Map::new();
    for (name, kind, default) in variables() {
        map.insert(name.into(), json!({ "kind": kind, "default": default }));
    }
    let text = serde_json::to_string_pretty(&json!({ "variables": map })).unwrap() + "\n";
    let path = contract_path();
    if std::env::var_os("UPDATE_CONTRACT").is_some() {
        std::fs::write(&path, text).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("{} is missing: run with UPDATE_CONTRACT=1", path.display()));
    assert_eq!(
        text, expected,
        "the configuration changed: run with UPDATE_CONTRACT=1 and review the diff"
    );
}

#[test]
fn every_variable_the_config_reads_is_listed() {
    let source = std::fs::read_to_string(
        [env!("CARGO_MANIFEST_DIR"), "src", "config.rs"]
            .iter()
            .collect::<PathBuf>(),
    )
    .unwrap();
    // The code before the tests: the variables are the `"BEELOT_…"` literals of `from_vars`.
    let code = source.split("#[cfg(test)]").next().unwrap();
    let mut read: Vec<&str> = code
        .split('"')
        .skip(1)
        .step_by(2)
        .filter(|literal| {
            literal.starts_with("BEELOT_")
                && literal
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        })
        .collect();
    read.sort_unstable();
    read.dedup();
    let mut listed: Vec<&str> = variables().into_iter().map(|(name, _, _)| name).collect();
    listed.sort_unstable();
    assert_eq!(
        read, listed,
        "add the variable to `variables()` in tests/config_contract.rs"
    );
}

/// Every variable the server reads reaches the container: `compose.yaml` passes it and `.env.example` lists it, so an
/// operator's `.env` value takes effect (US-256; `BEELOT_DAILY_DEAL_SECRET` and the Android settings were missing).
#[test]
fn every_operator_variable_reaches_the_container() {
    // Set by the image (`packaging/container/Dockerfile`) or by compose itself (the database on the compose network),
    // so the operator does not set them.
    let deployment_sets = [
        "BEELOT_BIND",
        "BEELOT_STATIC_DIR",
        "BEELOT_DATABASE_URL",
        "BEELOT_DATABASE_USERNAME",
    ];
    let read = |file: &str| {
        std::fs::read_to_string(
            [
                env!("CARGO_MANIFEST_DIR"),
                "..",
                "..",
                "packaging",
                "container",
                file,
            ]
            .iter()
            .collect::<PathBuf>(),
        )
        .unwrap()
    };
    let compose = read("compose.yaml");
    let example = read(".env.example");
    let mut missing = Vec::new();
    for (name, _, _) in variables() {
        if deployment_sets.contains(&name) {
            continue;
        }
        if !compose.contains(&format!("{name}:")) {
            missing.push(format!("{name} is not passed by compose.yaml"));
        }
        if !example.contains(name) {
            missing.push(format!("{name} is not listed in .env.example"));
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}
