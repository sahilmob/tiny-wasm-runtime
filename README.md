## Tiny WASM Runtime

#### A Rust Implementation for a simple WASM runtime to understand how WASM and bytecode interpreters work. It uses [nom](https://docs.rs/nom/latest/nom/) -- a parser combinator library-- under the hood to parse the WASM bytecode.

#### Current Status:

It can decode the following:

- WASM magic bytes and version (Module Header).
- An Empty Module.
- Section Header.
- Type, function, code, and function export sections.
- Function parameter and result types.
- Function Locals.
- `local.get`, `i32.add`, `call`, and `end` instructions.

It's capable of:

- Executing i32 Addition
- Calling exported functions by name.

## Running a module

With Rust and Cargo installed, run:

```sh
cargo run -- ./some-file.wasm
```

The module must export a function named `_start` with no parameters or results;
the runtime invokes it once. Only the WebAssembly subset listed above is
supported, and WASI and host imports are not supported.

This runtime implements a subset of WebAssembly; export decoding currently
supports function exports only.

[Original Guide](https://skanehira.github.io/writing-a-wasm-runtime-in-rust)
