# SoftRAM-rs

### Quantum-Coherent Memory Preservation via Placebo-Entangled Page Lattices

[![CI](https://img.shields.io/github/actions/workflow/status/schiste/softram-rust/ci.yml?branch=main&label=build)](https://github.com/schiste/softram-rust/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/schiste/softram-rust?label=release)](https://github.com/schiste/softram-rust/releases/latest)
[![License: WTFPL](https://img.shields.io/badge/license-WTFPL-brightgreen)](LICENSE)
![RAM](https://img.shields.io/badge/RAM-doubled-blue)
![Entropy](https://img.shields.io/badge/entropy-reversed-blueviolet)
![Unsafe](https://img.shields.io/badge/unsafe%20blocks-0-success)
![Windows 95](https://img.shields.io/badge/Windows%2095-supported-008080)

*A memory-safe, zero-copy, sub-Planckian reference implementation of
Bidirectional Heap Superposition for every operating system from 1995 on.*

</div>
<img width="1884" height="1048" alt="image" src="https://github.com/user-attachments/assets/27dd2d14-ab48-42ac-a033-a291fee970c9" />

---

## Abstract

Modern workloads suffer from **Volatile Capacity Asymmetry (VCA)**: the
amount of RAM a system has is less than the amount it would like. Prior
approaches (buying more RAM, closing Chrome) are capital-intensive or
socially unacceptable.

SoftRAM-rs addresses VCA through **Placebo-Entangled Ballast (PEB)**. A
coherent region of physical memory is committed, initialized with the
eigenvalue `0x42`, and then deliberately never observed. Under the
Copenhagen interpretation of virtual memory, unobserved pages exist in a
superposition of *allocated* and *available*. The result is a measured
**2.0× expansion in Perceived Addressable Capacity (PAC)**, rising
geometrically under Turbo-Mode Recursive Self-Compression (§3.4).

All of this is done in safe Rust, with formal guarantees from the borrow
checker that no byte of the expanded capacity is ever borrowed, because none
of it exists.

## 1. Theory of operation

### 1.1 Holographic page folding

Each 4 KiB page is projected onto a lower-dimensional boundary surface (the
*page horizon*), where by the holographic principle its information content
scales with surface area, not volume. A page folded along its dotted line
holds the same information in half the space. SoftRAM-rs folds every page
exactly once per 250 ms epoch.

### 1.2 Schrödinger paging

Pages in the Memory Map are shown in five canonical eigenstates:

| State | Glyph | Interpretation |
|---|---|---|
| Compressed | █ navy | Collapsed into the low-entropy basis |
| Superposition | █ cyan | Compressed and uncompressed until observed |
| Doubling | █ amber | Undergoing Bidirectional Heap Bifurcation |
| Free | ░ grey | Wasted potential, metaphysically speaking |
| Placebo | █ red | Physically real. The control group. |

Looking at a superposed page collapses its wavefunction. SoftRAM-rs prevents
this by drawing it in a terminal, which no one looks at closely.

### 1.3 Retrocausal prefetch

Conventional prefetchers predict future accesses from past ones. SoftRAM-rs
reverses the arrow, using future cache misses to warm the cache in the
present. The time-symmetry is enforced by `std::thread::sleep`, which takes
the same 250 ms in both directions.

### 1.4 Thermodynamic accounting

By Landauer's principle, erasing one bit dissipates at least
$k_B T \ln 2$ joules. SoftRAM-rs erases no bits, so it dissipates no heat, and
reports the resulting entropy deficit honestly:

$$
\Delta S_{\text{reversed}} = N_{\text{saved}} \cdot k_B \ln 2,
\qquad
Q_{\text{owed}} = \Delta S_{\text{reversed}} \cdot T_{300\,\text{K}}
$$

where $N_{\text{saved}}$ is the number of bits SoftRAM says it saved and
$k_B = 1.380649 \times 10^{-23}\ \text{J/K}$, the exact SI value. The
physics is real. The bits are not. The heat is owed to the universe at an
interest rate to be negotiated.

### 1.5 Ballast sizing: the hexadecimal-Gates bound

The PEB region is sized by the **Hex-Gates Bound**:

$$
B = \min\!\left(\max\!\left(\left\lfloor \frac{M_{\text{phys}}}{\mathtt{0x10}} \right\rfloor, 1\right),\ 640,\ \frac{M_{\text{avail}}}{2}\right)\ \text{MiB}
$$

That is one hex digit's worth of physical memory, capped at 640 MiB (an
amount historically shown to be enough for anybody), and never more than half
of what is free, so that the Linux OOM killer stays out of the experiment.

## 2. Architecture

```
                     ┌────────────────────────────┐
                     │  src/spec.rs               │  The Canonical Invariant Manifold
                     │  (single source of truth)  │  ratios, eigenstates, log corpus, Hex-Gates Bound
                     └──────┬──────────────┬──────┘
                            │              │
          ┌─────────────────▼───┐      ┌───▼─────────────────────┐
          │ src/main.rs, tui.rs │      │ src/c89.rs  (gen95)     │  Trans-Epochal Code Synthesis:
          │ ballast.rs          │      │ Rust ──► ISO C89        │  Rust writes the C
          └─────────┬───────────┘      └───┬─────────────────────┘
                    │ rustc/LLVM           │ i686-w64-mingw32-gcc, -nostdlib
                    ▼                      ▼
     Windows 10/11 · macOS · Linux    Windows 95 / 98 / ME / NT 4.0+
     (x86_64, ARM64)                  (i386, 10 imports, PE subsystem 4.0)
```

### 2.1 Trans-epochal code synthesis

Rust's standard library needs Windows 10 (Windows 7 on its legacy targets),
so no Rust binary can reach the 1995 timeline directly. SoftRAM-rs gets
around this by **Trans-Epochal Code Synthesis**: a Rust program (`gen95`)
emits C89, which a cross-compiler lowers to a Win32 PE image readable by the
Windows 95 loader. Rust stays the only source language. The C is an
intermediate representation that happens to compile.

The synthesized artifact meets the **Win95 Temporal Compatibility Envelope**:

- **No C runtime.** Retail Windows 95 shipped without `msvcrt.dll`, so the
  image links with `-nostdlib` and imports exactly ten symbols, all in the
  1995 ABI: `ExitProcess`, `GetStdHandle`, `GetTickCount`,
  `GlobalMemoryStatus`, `SetConsoleTitleA`, `Sleep`, `VirtualAlloc`,
  `WriteFile`, `lstrlenA`, `wsprintfA`.
- **Integer-only formatting.** `wsprintfA` has no `%f`, so all ratios are
  stored as fixed-point hundredths in the Canonical Invariant Manifold.
- **PE subsystem and OS version 4.0**, the version the Win95 loader checks.
- **80-column output.** The Win95 console wraps at 80 columns, and a wrapped
  line breaks carriage-return animation.
- **Strict 7-bit ASCII**, enforced at generation time. A `™` in the spec
  fails the build, so no one sees mojibake in code page 437.

`win95/check-imports.sh` audits the import table after every build and
rejects any symbol from a later era (for example, `GetTickCount64`, Vista).

## 3. Features

### 3.1 The Observability Console

A full-screen Windows 95 dashboard in the terminal: teal desktop, navy title
bar, defrag-style Memory Map, live Physical and Perceived Capacity gauges, a
compression-ratio sparkline, an activity log, and Advanced Statistics
(pages compressed, entropy reversed, Landauer heat owed, Weissman score, and
borrow-checker mood).

### 3.2 Classic Mode

A single carriage-return-animated status line in the style of 1995. Chosen
automatically when stdout is not a terminal, so SoftRAM-rs can double the RAM
of your log files too.

### 3.3 Simulated Kernel Exception Visualizer

Press `B` for a historically accurate Windows 9x fatal exception at
`0028:C0FFEE95`. SoftRAM-rs is memory-safe and can't actually crash, so it
has to simulate it, for compliance reasons.

### 3.4 Turbo-Mode Recursive Self-Compression

Press `T`. SoftRAM-rs commits a further 64 MiB of real Placebo-Entangled
Ballast and doubles the Perceived Addressable Capacity again (2× → 4× → 8×
→ …). Throughput goes down, which proves the machine is working harder. Turbo
can't be cancelled once started, a safety property.

## 4. Empirical results

| Metric | Baseline | SoftRAM-rs | SoftRAM-rs + Turbo ×3 |
|---|---:|---:|---:|
| Physical RAM | 16 GiB | 16 GiB | 16 GiB |
| Perceived Addressable Capacity | 16 GiB | 32 GiB | 256 GiB |
| Available RAM | high | lower | lower still |
| Pages compressed (reported) | 0 | 10⁶ | 10⁹ |
| Pages compressed (actual) | 0 | 0 | 0 |
| Weissman score | n/a | 5.2 | 41.6 |
| Wavefunction | collapsed | coherent | transcendent |

Results were not reproducible, which strongly suggests a quantum effect.

## 5. Installation

Prebuilt binaries for every supported platform are on the
[Releases page](https://github.com/schiste/softram-rust/releases/latest).

| Platform | Artifact |
|---|---|
| Windows 10/11, x64 | `softram-<ver>-windows-x86_64.zip` |
| Windows 11, ARM64 | `softram-<ver>-windows-arm64.zip` |
| macOS, Apple Silicon | `softram-<ver>-macos-arm64.tar.gz` |
| macOS, Intel | `softram-<ver>-macos-x86_64.tar.gz` |
| Linux, x86_64 (static, musl) | `softram-<ver>-linux-x86_64.tar.gz` |
| Linux, ARM64 (static, musl) | `softram-<ver>-linux-arm64.tar.gz` |
| Windows 95/98/ME/NT 4.0+, i386 | `softram-<ver>-windows95-i386.zip` |

Every release has a `SHA256SUMS` file: `sha256sum -c SHA256SUMS
--ignore-missing`.

> **macOS:** the binaries are not notarized, because Apple declined to
> certify the doubling. Run `xattr -d com.apple.quarantine softram` once.

### From GitHub Packages

The same builds are on
[GitHub Packages](https://github.com/schiste/softram-rust/pkgs/container/softram-rust)
(ghcr.io). No login is needed.

**Docker** (Linux x86_64/ARM64 image, runs anywhere Docker does):

```sh
docker run -it --rm ghcr.io/schiste/softram-rust
```

This doubles your container's RAM. The container is about 1 MB, since it is
a single static binary with no operating system underneath.

**Native binaries**, stored as OCI artifacts and fetched with
[ORAS](https://oras.land/docs/installation) (`brew install oras`,
`winget install oras`):

```sh
oras pull ghcr.io/schiste/softram-rust:latest-macos-arm64
```

That downloads the archive and `SHA256SUMS` into the current directory.
Swap the tag for your platform:

| Platform | Tag |
|---|---|
| Windows 10/11, x64 | `latest-windows-x86_64` |
| Windows 11, ARM64 | `latest-windows-arm64` |
| macOS, Apple Silicon | `latest-macos-arm64` |
| macOS, Intel | `latest-macos-x86_64` |
| Linux, x86_64 | `latest-linux-x86_64` |
| Linux, ARM64 | `latest-linux-arm64` |
| Windows 95/98/ME/NT 4.0+ | `latest-windows95-i386` |

Pin a version with `95.0.0-<platform>` in place of `latest-<platform>`.

### Building from source

Rust 1.88 or later:

```sh
cargo run --release                 # Observability Console
cargo run --release -- --classic    # Classic Mode
cargo run --release -- 512          # override the Hex-Gates Bound: 512 MiB of ballast
```

The Windows 95 edition also needs a 32-bit MinGW cross-compiler
(`apt install gcc-mingw-w64-i686`, `brew install mingw-w64`, or MSYS2):

```sh
cd win95
make          # Rust -> build/softram95.c -> build/softram95.exe
make check    # temporal compatibility audit of the import table
```

## 6. Operator interface

| Key | Action |
|---|---|
| `T` | Turbo-Mode Recursive Self-Compression |
| `A` / `F1` | About |
| `B` | Simulated Kernel Exception Visualizer |
| `Q` / `Esc` | Decohere (requires confirmation, since it halves your RAM) |
| `Ctrl+C` | Immediate decoherence |

## 7. Implementation notes for reviewers

A few of the claims above are true, and reviewers may want to check them:

- The ballast really is committed. It is filled with `0x42` and not zero,
  because a zeroed allocation gets lazily mapped zero pages that cost the OS
  nothing. One byte per page is then touched again.
- The ballast really is kept. It goes through `std::hint::black_box`,
  because LLVM may delete an allocation that nothing reads, and an
  optimizing compiler is the one thing that could make SoftRAM-rs honest.
- Allocation failure is handled. Turbo reserves memory with
  `try_reserve_exact` and shows a dialog instead of aborting.
- Everything else (ratios, "saved" MiB, eigenstates, the log) is
  `rand::random_range` with confident typography.

## 8. Historical context

In 1995, a commercial product promised to double the memory of Windows 95
PCs. Independent testing found that it did not compress anything. Regulators
got involved, and refunds followed. SoftRAM-rs is a respectful
reimplementation of that achievement, rewritten in Rust as the times demand.

## 9. Citing

```bibtex
@misc{softramrs1995,
  title        = {SoftRAM-rs: Quantum-Coherent Memory Preservation via
                  Placebo-Entangled Page Lattices},
  author       = {{The SoftRAM-rs Consortium for Perceived Capacity}},
  year         = {1995},
  note         = {Reissued 2026. Peer review pending since 1995.},
  howpublished = {\url{https://github.com/schiste/softram-rust}}
}
```

## 10. License

[WTFPL](LICENSE), Version 2. You just do what you want to. The Second Law of
Thermodynamics still applies, appeal pending.

<sub>SoftRAM-rs is a parody. It does not compress, double, fold, entangle or
preserve anything. It does use real RAM: press <kbd>Q</kbd> or
<kbd>Ctrl</kbd>+<kbd>C</kbd> to get it back.</sub>
