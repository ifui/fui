//! Records the exact target triple for the probe's system report.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let target = std::env::var("TARGET").unwrap_or_else(|_| "unknown-target".into());
    println!("cargo:rustc-env=FUI_PROBE_TARGET={target}");
}
