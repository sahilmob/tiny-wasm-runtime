## Tiny WASM Runtime

#### A Rust Implementation for a simple WASM runtime to understand how does WASM and bytecode interprets works. It uses [nom](https://docs.rs/nom/latest/nom/) -- a parser combinator library-- under the hood to parse the WASM bytecode.

#### Current Status:

It can decode the following:

- WASM magic bytes and version (Module Header).
- An Empty Module.
- Section Header.
- Initial Section Decoding.

[Original Guide](https://skanehira.github.io/writing-a-wasm-runtime-in-rust)
