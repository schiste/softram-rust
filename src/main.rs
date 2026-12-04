//! SoftRAM-rs: the modern edition (Windows 10/11, macOS, Linux).
//!
//! Like the 1995 original, it claims to double your RAM and in fact
//! takes some away by holding a buffer it never uses.

use softram_rs::ballast::{self, Ballast, MIB};
use softram_rs::{classic, spec, tui};
use std::io::IsTerminal;
use std::process::ExitCode;
use sysinfo::System;

const HELP: &str = "\
SoftRAM-rs 95.0 - doubles your RAM with advanced placebo technology

USAGE:
    softram [OPTIONS] [MB]

ARGS:
    [MB]               Waste exactly MB megabytes (default: 1/0x10 of RAM,
                       at most 640 MB, at most half of what is free)

OPTIONS:
    --classic          The 1995 look: one spinning line instead of the dashboard
    -h, --help         Print help. Help is not compressed.
    -V, --version      Print version, before and after doubling

DASHBOARD KEYS:
    T  Turbo Compress (wastes 64 MB more, doubles the claimed RAM again)
    A  About            B  Blue screen (simulated, we are memory-safe)
    Q  Quit (halves your RAM)
";

fn platform_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "Windows NT"
    } else if cfg!(target_os = "macos") {
        "macOS"
    } else if cfg!(target_os = "linux") {
        "Linux"
    } else {
        "an unknown OS"
    }
}

struct Args {
    classic: bool,
    ballast_mb: Option<u64>,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args { classic: false, ballast_mb: None };
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--classic" => args.classic = true,
            "-h" | "--help" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            "-V" | "--version" => {
                let major: u32 = env!("CARGO_PKG_VERSION_MAJOR").parse().unwrap_or(95);
                println!("softram {} (after doubling: {}.0.0)", env!("CARGO_PKG_VERSION"), major * 2);
                std::process::exit(0);
            }
            mb => match mb.parse::<u64>() {
                Ok(mb) if mb > 0 => args.ballast_mb = Some(mb),
                Ok(_) => return Err("0 MB of ballast would be honest. SoftRAM does not do honest.".into()),
                Err(_) => return Err(format!("unknown argument {mb:?} (try --help)")),
            },
        }
    }
    Ok(args)
}

fn main() -> ExitCode {
    let args = match parse_args() {
        Ok(args) => args,
        Err(e) => {
            eprintln!("softram: {e}");
            return ExitCode::from(2);
        }
    };

    let mut sys = match System::new() {
        Ok(sys) => sys,
        Err(e) => {
            eprintln!("[FAIL] SoftRAM could not find your RAM to double: {e}");
            return ExitCode::FAILURE;
        }
    };
    sys.refresh_memory();
    let total_mb = sys.total_memory() / MIB;
    let available_mb = sys.available_memory() / MIB;
    let ballast_mb = args.ballast_mb.unwrap_or_else(|| ballast::policy_mb(total_mb, available_mb));

    // The dashboard needs a real terminal; pipes and logs get the 1995 look.
    let classic = args.classic || !std::io::stdout().is_terminal();

    if classic {
        println!("{}", spec::RULE);
        println!("{}", spec::product_line());
        println!("   {} for {}", spec::MODERN_SUBTITLE, platform_name());
        println!("{}", spec::RULE);
        println!("Detected Physical RAM : {total_mb} MB");
        println!("Target Virtual RAM    : {} MB (2.0x Quantum Expansion)", total_mb * 2);
        println!("\n[INIT] Engaging borrow-checked memory compression...");
    }

    let mut placebo = Ballast::default();
    if let Err(e) = placebo.grow(ballast_mb) {
        eprintln!("[FAIL] Not enough RAM to waste {ballast_mb} MB ({e}). Please buy more RAM.");
        return ExitCode::FAILURE;
    }

    if classic {
        println!("[OK]   Allocated {ballast_mb} MB of proprietary placebo buffer.");
        println!("Press Ctrl+C to stop doubling your RAM.\n");
        classic::run(&mut sys);
        return ExitCode::SUCCESS;
    }

    match tui::run(sys, placebo) {
        Ok(()) => {
            println!("SoftRAM stopped. Your RAM has been halved back to {total_mb} MB.");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("softram: terminal error: {e}");
            ExitCode::FAILURE
        }
    }
}
