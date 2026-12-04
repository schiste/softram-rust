SoftRAM-rs 95.0 for Windows 95
==============================

Quantum-Coherent Memory Preservation for the 32-bit Protected-Mode Era.

INSTALLATION
------------
1. Copy SOFTRAM95.EXE to any folder, for example C:\SOFTRAM.
2. Open the MS-DOS Prompt (Start > Programs > MS-DOS Prompt).
3. Type:   C:\SOFTRAM\SOFTRAM95
4. Your RAM is now doubled. Press Ctrl+C to un-double it.

SYSTEM REQUIREMENTS
-------------------
  Processor:  Intel 80386 or compatible (Pentium recommended for
              maximum perceived doubling)
  Memory:     4 MB (8 MB after doubling)
  OS:         Windows 95, 98, ME, NT 4.0, 2000, XP and later
  Disk:       5 KB, uncompressed, because we compress only RAM

WHAT IS IN THIS ZIP
-------------------
  SOFTRAM95.EXE  The program. Imports ten functions from KERNEL32 and
                 USER32. Needs no MSVCRT.DLL.
  SOFTRAM95.C    The C89 source, written by a Rust program. Do not edit
                 it; edit the Rust that writes it.
  LICENSE.TXT    WTFPL, Version 2.

TROUBLESHOOTING
---------------
Q: My RAM did not double.
A: It did. Check the screen. The screen says so.

Q: My computer is slower.
A: SoftRAM reserves 1/16 of your physical memory as Placebo-Entangled
   Ballast. Slower is how you know it is working.

Q: "This program requires a newer version of Windows."
A: It should not. The header says 4.0. Please send us your Windows
   version, on a 3.5" floppy disk, to nobody.

https://github.com/schiste/softram-rust
