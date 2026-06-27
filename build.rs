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
    if let Ok(dir) = env::var("LIBPFF_LIB_DIR") {
        println!("cargo:rustc-link-search=native={dir}");
    }
    // libpff's shared/static library name.
    println!("cargo:rustc-link-lib=pff");
    println!("cargo:rerun-if-env-changed=LIBPFF_LIB_DIR");
}
