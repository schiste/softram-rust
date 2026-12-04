//! Writes the Windows 95 edition's C89 source.
//!
//!   cargo run --bin gen95 -- win95/build/softram95.c
//!   cargo run --bin gen95            # to stdout

use std::io::Write;

fn main() {
    let src = softram_rs::c89::generate();
    match std::env::args().nth(1) {
        Some(path) => {
            if let Some(dir) = std::path::Path::new(&path).parent() {
                std::fs::create_dir_all(dir).expect("create output directory");
            }
            std::fs::write(&path, src).unwrap_or_else(|e| panic!("write {path}: {e}"));
            eprintln!("gen95: wrote {path}");
        }
        None => std::io::stdout().write_all(src.as_bytes()).expect("write stdout"),
    }
}
