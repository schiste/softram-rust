//! The 1995 look: one spinning status line, plus a fake log line now and then.
//! Used with `--classic`, or automatically when stdout is not a terminal.

use crate::ballast::MIB;
use crate::spec;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;
use sysinfo::System;

pub fn run(sys: &mut System) {
    let mut out = io::stdout().lock();
    let (s_lo, s_hi) = spec::SAVED_FACTOR_HUNDREDTHS;
    let (r_lo, r_hi) = spec::RATIO_HUNDREDTHS;

    for tick in 0u32.. {
        sys.refresh_memory();
        let used_mb = sys.used_memory() / MIB;
        let saved_mb = used_mb * u64::from(rand::random_range(s_lo..=s_hi)) / 100;
        let ratio = f64::from(rand::random_range(r_lo..=r_hi)) / 100.0;

        let mut line = String::new();
        if tick % spec::LOG_EVERY_TICKS == spec::LOG_EVERY_TICKS - 1 {
            let msg = spec::FAKE_LOG[rand::random_range(0..spec::FAKE_LOG.len())];
            line.push_str(&format!("\r[LOG]  {msg:<78}\n"));
        }
        line.push_str(&format!(
            "\r[{}] Compressing pages... Real Used: {used_mb} MB | \"Saved\": {saved_mb} MB | Ratio: {ratio:.2}:1   ",
            spec::SPINNER[tick as usize % spec::SPINNER.len()],
        ));

        // A closed pipe (`softram --classic | head`) ends the program.
        if out.write_all(line.as_bytes()).and_then(|()| out.flush()).is_err() {
            return;
        }
        thread::sleep(Duration::from_millis(spec::TICK_MS.into()));
    }
}
