use std::env;

// Link against libpff. Override search dir with LIBPFF_LIB_DIR if installed
// somewhere non-standard (common on Windows). On Linux/macOS pkg-config-installed
// libpff is usually found automatically via the system linker path.
fn main() {
    // Only link the C library when the `libpff` feature is enabled. Without it
    // the crate builds (and tests run) with no native dependency.
    if env::var("CARGO_FEATURE_LIBPFF").is_err() {
        return;
    }
    // Search order: explicit LIBPFF_LIB_DIR override first, then the vendored
    // static lib shipped in-tree (third_party/libpff/lib) so the default
    // `cargo build --release --features libpff` works with no setup on the
    // platform that lib was built for.
    if let Ok(dir) = env::var("LIBPFF_LIB_DIR") {
        println!("cargo:rustc-link-search=native={dir}");
    }
    let manifest = env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let vendored = format!("{manifest}/third_party/libpff/lib");
    if std::path::Path::new(&vendored).is_dir() {
        println!("cargo:rustc-link-search=native={vendored}");
    }
    // Library name differs by toolchain: the libyal MSVC build produces
    // `libpff.lib`/`libpff.dll`, while autotools/pkg-config installs use the
    // `pff` base name (`libpff.so` / `libpff.dylib`). An explicit override
    // wins for unusual setups.
    let link_name = env::var("LIBPFF_LINK_NAME").unwrap_or_else(|_| {
        let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
        if msvc { "libpff".to_string() } else { "pff".to_string() }
    });
    println!("cargo:rustc-link-lib={link_name}");
    println!("cargo:rerun-if-env-changed=LIBPFF_LIB_DIR");
    println!("cargo:rerun-if-env-changed=LIBPFF_LINK_NAME");
}
