# Simple Expression Compiler

This project is a simple compiler for a subset of S-expression-based arithmetic expressions, targeting x86_64 assembly and running on macOS. It is implemented in Rust and uses NASM for assembling generated code.

## Features
- Parses and compiles arithmetic S-expressions (e.g., `(+ 1 2)`, `(- 3 1)`).
- Generates x86_64 assembly code.
- Assembles and links code to produce native executables.
- Includes a minimal runtime in Rust for program startup.
- Test suite with example S-expression programs.

## Project Structure
- `src/` — Rust source code for the compiler
- `runtime/` — Startup code and runtime support
- `test/` — Test S-expression files and generated assembly
- `Makefile` — Build and test automation
- `Cargo.toml` — Rust project configuration

## Build & Run
### Prerequisites
- Rust (with `cargo`)
- NASM (Netwide Assembler)
- macOS (tested on x86_64)

### Compile and Run a Test
To compile and run a test S-expression (e.g., `test/add.snek`):

```
make test/add.run
./test/add.run
```

### Run All Tests
```
cargo test
```

## Adding New Tests
1. Write your S-expression in a new `.snek` file in the `test/` directory.
2. Run `make test/yourtest.run` to compile and execute it.

## Cleaning Up
```
make clean
```

## Troubleshooting
- Ensure NASM and Rust are installed and available in your PATH.
- If you see linker errors about `libour_code.a`, delete `runtime/our_code.o` and `runtime/libour_code.a` and rebuild.

## License
MIT License
