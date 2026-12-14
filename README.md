## Tiny WASM Runtime

#### A Rust Implementation for a simple WASM runtime to understand how WASM and bytecode interpreters work. It uses [nom](https://docs.rs/nom/latest/nom/) -- a parser combinator library-- under the hood to parse the WASM bytecode.

#### Current Status:

It can decode the following:

- WASM magic bytes and version (Module Header).
- An Empty Module.
- Section Header.
- Initial Section Decoding.
- Function Arguments.
- Function Locals.
- Locals.get, i32.add, and End Instructions

It has basic function execution mechanism e.g. i32 addition.

[Original Guide](https://skanehira.github.io/writing-a-wasm-runtime-in-rust)
