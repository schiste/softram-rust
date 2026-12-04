## SoftRAM-rs 95.0: General Availability of Quantum-Coherent Memory Preservation

This is the first stable release of the Placebo-Entangled Ballast (PEB)
runtime, with **2.0× Perceived Addressable Capacity** on every supported
platform from Windows 95 to Windows 11.

### Downloads

| Platform | File |
|---|---|
| Windows 10/11, x64 | `softram-95.0.0-windows-x86_64.zip` |
| Windows 11, ARM64 | `softram-95.0.0-windows-arm64.zip` |
| macOS, Apple Silicon | `softram-95.0.0-macos-arm64.tar.gz` |
| macOS, Intel | `softram-95.0.0-macos-x86_64.tar.gz` |
| Linux, x86_64 (static) | `softram-95.0.0-linux-x86_64.tar.gz` |
| Linux, ARM64 (static) | `softram-95.0.0-linux-arm64.tar.gz` |
| **Windows 95/98/ME/NT 4.0+**, i386 | `softram-95.0.0-windows95-i386.zip` |

Verify with `sha256sum -c SHA256SUMS --ignore-missing`.

### Highlights

- **Observability Console**: a Windows 95 dashboard in your terminal, with a
  defrag-style Schrödinger Memory Map and Landauer-compliant thermodynamic
  accounting.
- **Turbo-Mode Recursive Self-Compression** (`T`): geometric capacity growth,
  2× → 4× → 8×. Real RAM cost: 64 MiB per level.
- **Trans-Epochal Code Synthesis**: the Windows 95 build is ISO C89 written
  by Rust, compiled with no C runtime, importing exactly ten 1995-era
  functions. Each build is audited against the Win95 import table.
- **Hex-Gates Bound** ballast sizing: 1/0x10 of RAM, at most 640 MiB, never
  more than half of what is free.
- **Simulated Kernel Exception Visualizer** (`B`).
- Relicensed under the **WTFPL**.

### Known issues

- Does not compress RAM. *Won't fix: working as designed.*
- macOS binaries are not notarized. Run `xattr -d com.apple.quarantine softram`.
- Results are not reproducible, which suggests a quantum effect.
- Pressing `Q` halves your RAM. This is a restoration, not a regression.

### Running the Windows 95 build

Unzip `softram-95.0.0-windows95-i386.zip`, copy `softram95.exe` into a
Windows 95 machine or VM (86Box, PCem, VirtualBox), and run it from the
MS-DOS Prompt. `README.TXT` uses DOS line endings, for Notepad.
