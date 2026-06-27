//! ostconverter — read an Outlook .ost (or .pst) via libpff and export every
//! message as a standalone .eml file (mirroring the folder tree) or into per-folder
//! .mbox files. The output re-imports cleanly into a new Outlook account, either by
//! dragging .eml files in or by pointing an IMAP client at the .mbox files.
//!
//! Note: new Outlook (the web-wrapper) does NOT import .pst directly. Exporting to
//! standard mail formats is the portable path; that's why this tool targets .eml/.mbox.
//!
//! The OST reader is the `libpff` feature (off by default, since it needs the system
//! libpff C library). The pure message-assembly logic lives in `eml` and is always
//! built and unit-tested.

mod eml;

#[cfg(feature = "libpff")]
mod ffi;
#[cfg(feature = "libpff")]
mod pff;

use clap::{Parser, ValueEnum};
use std::path::PathBuf;

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum)]
enum Format {
    /// One .eml file per message, in a directory tree mirroring OST folders.
    Eml,
    /// One .mbox file per folder (Unix mbox, "From " separated).
    Mbox,
}

#[derive(Parser, Debug)]
#[command(
    name = "ostconverter",
    about = "Convert an Outlook .ost into .eml/.mbox for import into a new Outlook account",
    version
)]
struct Args {
    /// Path to the source .ost (or .pst) file.
    input: PathBuf,

    /// Output directory (created if missing).
    #[arg(short, long, default_value = "ost-export")]
    out: PathBuf,

    /// Output format.
    #[arg(short, long, value_enum, default_value_t = Format::Eml)]
    format: Format,
}

fn main() {
    let args = Args::parse();
    if let Err(e) = run(&args) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

#[cfg(not(feature = "libpff"))]
fn run(_args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    Err("built without the `libpff` feature; rebuild with `--features libpff` \
         (and the libpff C library installed) to read .ost files"
        .into())
}

#[cfg(feature = "libpff")]
fn run(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    use pff::{Item, PffFile};
    use std::fs;
    use std::io::Write;
    use std::path::Path;

    #[derive(Default)]
    struct Stats {
        folders: usize,
        messages: usize,
        errors: usize,
    }

    /// Reconstruct an .eml from a message item, then assemble via the pure layer.
    fn build_eml(folder: &Item, index: i32) -> Result<String, pff::PffError> {
        let msg = folder.sub_message(index)?;
        let headers = msg.transport_headers()?;
        let html = msg.html_body()?;
        let text = msg.plain_text_body()?;
        Ok(crate::eml::assemble_eml(
            headers.as_deref(),
            html.as_deref(),
            text.as_deref(),
        ))
    }

    fn export_eml(folder: &Item, index: i32, out_dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
        let eml = build_eml(folder, index)?;
        let path = out_dir.join(format!("msg_{index:06}.eml"));
        fs::File::create(path)?.write_all(eml.as_bytes())?;
        Ok(())
    }

    fn walk(folder: &Item, out_dir: &Path, format: Format, stats: &mut Stats) -> Result<(), Box<dyn std::error::Error>> {
        fs::create_dir_all(out_dir)?;
        stats.folders += 1;

        let n_msgs = folder.num_sub_messages().unwrap_or(0);
        if n_msgs > 0 {
            match format {
                Format::Eml => {
                    for i in 0..n_msgs {
                        match export_eml(folder, i, out_dir) {
                            Ok(()) => stats.messages += 1,
                            Err(e) => {
                                stats.errors += 1;
                                eprintln!("  msg {i} in {}: {e}", out_dir.display());
                            }
                        }
                    }
                }
                Format::Mbox => {
                    let mut mbox = fs::File::create(out_dir.join("messages.mbox"))?;
                    for i in 0..n_msgs {
                        match build_eml(folder, i) {
                            Ok(eml) => {
                                mbox.write_all(crate::eml::mbox_entry(&eml).as_bytes())?;
                                stats.messages += 1;
                            }
                            Err(e) => {
                                stats.errors += 1;
                                eprintln!("  msg {i} in {}: {e}", out_dir.display());
                            }
                        }
                    }
                }
            }
        }

        let n_sub = folder.num_sub_folders().unwrap_or(0);
        for i in 0..n_sub {
            let sub = folder.sub_folder(i)?;
            let raw = sub.name()?.unwrap_or_else(|| format!("folder_{i}"));
            let safe = crate::eml::sanitize(&raw);
            let sub_dir = out_dir.join(if safe.is_empty() { format!("folder_{i}") } else { safe });
            println!("Folder: {}", sub_dir.display());
            walk(&sub, &sub_dir, format, stats)?;
        }
        Ok(())
    }

    if !args.input.exists() {
        return Err(format!("input file not found: {}", args.input.display()).into());
    }
    fs::create_dir_all(&args.out)?;

    let input = args.input.to_string_lossy().into_owned();
    println!("Opening {input} ...");
    let file = PffFile::open(&input)?;
    let root = file.root_folder()?;

    let mut stats = Stats::default();
    walk(&root, &args.out, args.format, &mut stats)?;

    println!(
        "\nDone. {} folders, {} messages exported ({} errors) -> {}",
        stats.folders,
        stats.messages,
        stats.errors,
        args.out.display()
    );
    if args.format == Format::Eml {
        println!("Import: drag the .eml files into a folder in new Outlook, or re-upload via IMAP.");
    } else {
        println!("Import: point an IMAP-capable client at the .mbox files, then let Outlook sync.");
    }
    Ok(())
}
