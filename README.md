# Machcompat

Experimental Rust-based Mach-O compatibility layer using FrostJIT as the ARM64 backend.

Run macOS ARM64 binaries on Linux.

Status: early work in progress. It runs minimal static ARM64 Mach-O programs
that use `LC_MAIN` and the Darwin `exit` system call.

## Build and test

Clone with the FrostJIT submodule:

```sh
git clone --recurse-submodules https://github.com/sloppyman2567/machcompat.git
cd machcompat
```

Build and test. Cargo calls `make` inside the submodule to build `libfrostjit.a`.

```sh
cargo test
cargo run -- --version
cargo run -- path/to/program
```

`--version` prints the Machcompat version. The command returns the guest program's exit code.

See [Docs/Architecture.md](Docs/Architecture.md) for the current layout and limits.
