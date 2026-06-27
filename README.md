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

## Dependencies

- Rust (cargo).
- **libpff** (libyal) — provides the OST/PST parser this links against.
  - Linux: `apt install libpff-dev` (or build from https://github.com/libyal/libpff).
  - macOS: `brew install libpff`.
  - Windows: build libpff from source (MSVC or MSYS2), then point the linker at it:
    ```
    set LIBPFF_LIB_DIR=C:\path\to\libpff\lib
    ```
    The DLL must also be on `PATH` (or next to the .exe) at runtime.

## Build

```
cargo build --release
```

`build.rs` links `pff` and honours the `LIBPFF_LIB_DIR` env var for the search path.

## Usage

```
ostconverter <input.ost> [--out DIR] [--format eml|mbox]
```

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

## Limitations

- Exports message **headers + body** (HTML preferred, plain-text fallback).
  Attachments and non-mail items (contacts, calendar, tasks) are not exported.
- Encrypted/password-protected stores are not handled.
