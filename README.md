# ostconverter

Extract every message from an old Outlook **.ost** (or **.pst**) file and write it
as portable **.eml** files (folder tree mirrored on disk) or per-folder **.mbox**
files, so an old IMAP mailbox can be re-imported into a new Outlook.

## Why not a real `.pst`?

`.ost` and `.pst` share the same on-disk format (libyal PFF / Microsoft NDB).
**Reading** it is solved (libpff). **Writing** a valid `.pst` has no working
open-source implementation — the commercial OST→PST tools exist precisely because
that half is hard. So the practical migration path is to export to a standard mail
format and import that:

- **.eml** — drag the files into a folder in Outlook / Thunderbird.
- **.mbox** — import via Thunderbird (ImportExportTools NG) or serve over IMAP.

New Outlook (the web wrapper) does **not** import `.pst` at all, so `.eml`/`.mbox`
is the only route there anyway.

## Build

Two build modes:

```
# 1. Default — pure Rust, NO native dependency. Builds the binary + runs all
#    unit tests, but the binary cannot read .ost (it errors at runtime).
cargo build --release

# 2. With the OST reader (libpff). This is the working converter:
cargo build --release --features libpff
```

The `libpff` build links the **libyal PFF** C library. A prebuilt **static x64
MSVC** `libpff.lib` (zlib statically included) is vendored at
`third_party/libpff/lib/`, so on `x86_64-pc-windows-msvc` the command above
links with no extra setup and needs no DLL at runtime.

`build.rs` resolution order for the library:
1. `LIBPFF_LIB_DIR` env var (explicit search path) — use for other platforms.
2. The vendored `third_party/libpff/lib`.

Library base name: `libpff` on MSVC, `pff` elsewhere (override with
`LIBPFF_LINK_NAME`).

### Other platforms

- Linux: `apt install libpff-dev` then `LIBPFF_LIB_DIR=/usr/lib cargo build --release --features libpff`.
- macOS: `brew install libpff`.
- Rebuilding the vendored Windows lib: the static lib was produced by compiling
  the libyal `libpff-alpha-20231205` source tree (plus zlib 1.3.1) with MSVC
  `cl /MD /O2` and `lib`; see `third_party/libpff/build_pff.bat`.

> Note: libpff is LGPL and zlib carries the zlib license; the vendored static
> archive bundles both. Fine for personal/internal use — review before redistribution.

## Usage

```
ostconverter <input.ost> [--out DIR] [--format eml|mbox] [--verbose]
```

`-v`/`--verbose` logs each message as it is created, with its folder, output
file, From, and Subject.

Examples:

```
# Default: .eml tree under ./ost-export
ostconverter old-account.ost

# One mbox per folder, custom output dir
ostconverter old-account.ost --out export --format mbox
```

## Tests

```
cargo test                    # pure logic + fixture signature check (no libpff needed)
cargo test --features libpff  # also runs a full parse of the sample mailbox
```

- `src/eml.rs` — 10 unit tests for header/body assembly, CRLF normalization,
  mbox `>From` quoting, and path sanitization.
- `tests/fixture.rs` — verifies `tests/fixtures/sample.pst` is a real PFF file
  (`!BDN` magic). `.ost`/`.pst` share the format, so it exercises the same reader.

The sample fixture comes from the
[mcp-pst](https://github.com/smorand/mcp-pst) project's test data.

> Windows note: if the `cargo` shim in `~/.cargo/bin` is blocked by an App
> Control / WDAC policy, call the toolchain binary directly:
> `~/.rustup/toolchains/stable-x86_64-pc-windows-msvc/bin/cargo.exe test`.

## Import into new Outlook

1. Run the tool to produce `.eml`/`.mbox`.
2. **.eml**: open new Outlook, select/create the target folder, drag the `.eml`
   files in. (Classic Outlook: same drag-and-drop, or use a 3rd-party EML importer.)
3. **.mbox**: import into Thunderbird with ImportExportTools NG, or point any
   IMAP-capable client at the files and let Outlook sync from the server.

> If the old account is still a live IMAP account, the simplest path is to just
> re-add the IMAP account in new Outlook — the server already holds the mail and
> no conversion is needed.

## Body extraction

The body is taken in this order of preference:

1. **HTML** body (`PR_BODY_HTML`).
2. **Plain text** body. The file's ASCII codepage is set to Windows-1252 on
   open, otherwise libpff reports codepage-string plain bodies as "not
   available" and they come out empty.
3. **RTF** body. Outlook/Exchange often store the body *only* as compressed RTF
   with no plain/HTML entry. `src/rtf.rs` reconstructs it: if the RTF is
   encapsulated HTML (`\fromhtml1`, MS-OXRTFEX) the HTML is rebuilt; otherwise
   the RTF is stripped to readable plain text.

## Limitations

- Attachments and non-mail items (contacts, calendar, tasks) are not exported.
- Encrypted/password-protected stores are not handled.
- RTF deencapsulation is best-effort, not a full RTF reader.
