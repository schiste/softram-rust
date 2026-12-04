//! The placebo buffer: the one part of SoftRAM that really does something.

use crate::spec;
use std::collections::TryReserveError;
use std::hint::black_box;

pub const MIB: u64 = 1_048_576;
const PAGE: usize = 4096;

/// Ballast size in MiB: the spec policy (1/16 of RAM, at most 640 MB),
/// but never more than half of what is free, so SoftRAM wastes RAM
/// without getting the OOM killer involved.
pub fn policy_mb(total_mb: u64, available_mb: u64) -> u64 {
    let total = u32::try_from(total_mb).unwrap_or(u32::MAX);
    let by_policy = u64::from(spec::BALLAST.size_mb(total));
    by_policy.min(available_mb / 2).max(1)
}

/// Memory held and never read.
#[derive(Default)]
pub struct Ballast {
    chunks: Vec<Vec<u8>>,
}

impl Ballast {
    /// Commits `mb` more MiB of real RAM. Fails without aborting if the
    /// allocator says no.
    pub fn grow(&mut self, mb: u64) -> Result<(), TryReserveError> {
        let len = usize::try_from(mb * MIB).unwrap_or(usize::MAX);
        let mut chunk = Vec::new();
        chunk.try_reserve_exact(len)?;
        // A non-zero fill writes every byte, so the OS must back every page
        // with real RAM. A zeroed Vec would get free lazy zero pages.
        chunk.resize(len, 0x42);
        for page in chunk.chunks_mut(PAGE) {
            page[0] = 0xFF;
        }
        // Nothing ever reads the chunk, so LLVM could legally delete the
        // allocation. black_box makes the optimizer assume it is observed.
        self.chunks.push(black_box(chunk));
        Ok(())
    }

    pub fn mb(&self) -> u64 {
        self.chunks.iter().map(|c| c.len() as u64).sum::<u64>() / MIB
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_is_a_hex_digit_capped_at_640() {
        assert_eq!(policy_mb(16_384, 16_384), 640); // 16 GB: 1024 -> capped
        assert_eq!(policy_mb(4_096, 4_096), 256);
        assert_eq!(policy_mb(16, 16), 1); // the 1995 box
    }

    #[test]
    fn policy_leaves_half_the_free_ram() {
        assert_eq!(policy_mb(16_384, 300), 150);
        assert_eq!(policy_mb(16_384, 0), 1);
    }

    #[test]
    fn grow_really_holds_memory() {
        let mut b = Ballast::default();
        b.grow(2).unwrap();
        b.grow(1).unwrap();
        assert_eq!(b.mb(), 3);
    }
}
