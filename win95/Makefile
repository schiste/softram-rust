# SoftRAM 95 build: Rust (gen95) -> C89 -> MinGW -> Win32 4.0 .exe
#
#   make            generate build/softram95.c and compile build/softram95.exe
#   make check      verify the .exe only imports Win95-era APIs
#
# Needs cargo, plus a 32-bit MinGW cross compiler:
#   Debian/Ubuntu:  apt install gcc-mingw-w64-i686 binutils-mingw-w64-i686
#   macOS:          brew install mingw-w64
#   Windows:        MSYS2 package mingw-w64-i686-gcc

OBJDUMP ?= i686-w64-mingw32-objdump
CARGO   ?= cargo

# make predefines CC=cc, so `?=` would never apply.
ifeq ($(origin CC),default)
CC = i686-w64-mingw32-gcc
endif

SRC = build/softram95.c
EXE = build/softram95.exe

# 386 instructions only (Win95's minimum CPU). No CRT, no stack protector
# or probes, no SEH unwind tables.
CFLAGS  = -std=c89 -pedantic -Os -march=i386 -Wall -Wextra -Werror \
          -ffreestanding -fno-stack-protector -fno-asynchronous-unwind-tables \
          -mno-stack-arg-probe -fno-ident

# Win95 checks for subsystem/OS version 4.0. Newer binutils turn on
# ASLR/NX flags by default; Win95 ignores them, so disable them.
LDFLAGS = -nostdlib -s -Wl,-e,_entry \
          -Wl,--subsystem,console:4.0 \
          -Wl,--major-os-version,4,--minor-os-version,0 \
          -Wl,--disable-dynamicbase,--disable-nxcompat \
          -Wl,--image-base,0x400000

LIBS    = -lkernel32 -luser32

all: $(EXE)

# Regenerate whenever the spec or the emitter changes.
$(SRC): ../src/spec.rs ../src/c89.rs ../src/bin/gen95.rs
	$(CARGO) run --quiet --release --manifest-path ../Cargo.toml --bin gen95 -- $@

$(EXE): $(SRC)
	$(CC) $(CFLAGS) $< -o $@ $(LDFLAGS) $(LIBS)

check: $(EXE)
	OBJDUMP=$(OBJDUMP) ./check-imports.sh $<

clean:
	rm -rf build

.PHONY: all check clean
