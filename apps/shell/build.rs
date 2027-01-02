//! The server of the app (ADR-014): CI gives its https origin as `VITE_BEELOT_API_BASE`, the same value the web build reads
//! (`crates/beelot-server/web/src/lib/api/app-address.ts`), and the passkeys belong to its host. Nothing in the code fixes it.

fn main() {
    println!("cargo:rerun-if-env-changed=VITE_BEELOT_API_BASE");
    let base = std::env::var("VITE_BEELOT_API_BASE").unwrap_or_default();
    let authority = match base.strip_prefix("https://") {
        Some(rest) if !rest.is_empty() && !rest.contains(['/', '?', '#', '@', ' ']) => rest,
        _ => panic!("VITE_BEELOT_API_BASE must be the server's https origin, such as https://host (ADR-014), not {:?}", base),
    };
    let host = authority.split(':').next().unwrap_or_default();
    if host.is_empty() {
        panic!("VITE_BEELOT_API_BASE has no host (ADR-014), not {:?}", base);
    }
    println!("cargo:rustc-env=BEELOT_APP_ORIGIN=https://{authority}");
    println!("cargo:rustc-env=BEELOT_APP_RP_ID={host}");
    tauri_build::build()
}
