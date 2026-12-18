# Architecture

Machcompat is an experiment in running macOS ARM64 programs on x86_64 Linux.

The first slice is a small Rust runner. It parses a 64-bit ARM64 Mach-O
executable, maps its segments into a FrostJIT CPU, and starts at the `LC_MAIN`
entry point. The only Darwin system call it handles is `exit` (number 1),
called with `svc #0x80`.

## Layout

- `Source/` holds the Rust library and the `machcompat` command.
- `Tests/` holds integration tests and a small Mach-O fixture builder.
- `Fixtures/` holds source for real Mach-O test programs built with
  `clang` and `ld64.lld`.
- `Tools/Build.rs` builds `libfrostjit.a` from the submodule and links it.
- `External/bifrost-emu/` is the FrostJIT submodule. The build uses its
  standalone CPU library and the C API in `Include/FrostJIT/frost_cpu.h`.
- `Docs/` holds design notes.

Top-level folder names use TitleCase.

## Current limits

- Only `MH_EXECUTE` files with ARM64 code and an `LC_MAIN` command run.
- Static executables from `ld64.lld` run when they have no dylibs or fixups.
  `LC_LOAD_DYLINKER` and `LC_DYLD_INFO` with zero bind, rebase, weak-bind,
  and lazy-bind sizes are accepted.
- Dynamic binaries that need dyld, chained fixups, dylibs, or nonzero
  bind/rebase fixups are rejected.
- Only the `exit` Darwin system call is handled.
- No command-line arguments or environment are placed on the stack yet.
- x86_64 code, fat binaries, and 32-bit Mach-O files are not supported.
