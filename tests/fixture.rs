//! Integration test for the bundled sample mailbox.
//!
//! `.ost` and `.pst` share the PFF on-disk format; the fixture is a small
//! sample store. This test verifies it is a genuine PFF file (magic `!BDN`)
//! so the libpff-backed path has real input to run against. Parsing the
//! contents requires the `libpff` feature + the libpff C library, so that
//! deeper check is gated below.

use std::path::PathBuf;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("sample.pst")
}

#[test]
fn fixture_is_a_valid_pff_file() {
    let data = std::fs::read(fixture()).expect("fixture sample.pst must exist");
    assert!(data.len() > 512, "PFF file should have at least a header block");
    // PFF/OST/PST files start with the ASCII signature "!BDN".
    assert_eq!(&data[0..4], b"!BDN", "missing PFF magic signature");
}

/// Full parse smoke test — only when built with the libpff backend.
#[cfg(feature = "libpff")]
#[test]
fn libpff_opens_fixture() {
    use std::process::Command;
    let out = tempfile_dir();
    let status = Command::new(env!("CARGO_BIN_EXE_ostconverter"))
        .arg(fixture())
        .arg("--out")
        .arg(&out)
        .status()
        .expect("run ostconverter binary");
    assert!(status.success(), "ostconverter exited non-zero on fixture");
    // At least one .eml should have been written somewhere under the out dir.
    let count = walkdir_eml_count(&out);
    assert!(count > 0, "expected at least one exported .eml");
}

#[cfg(feature = "libpff")]
fn tempfile_dir() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("ostconv_test_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(feature = "libpff")]
fn walkdir_eml_count(dir: &std::path::Path) -> usize {
    let mut n = 0;
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                n += walkdir_eml_count(&p);
            } else if p.extension().map(|x| x == "eml").unwrap_or(false) {
                n += 1;
            }
        }
    }
    n
}
