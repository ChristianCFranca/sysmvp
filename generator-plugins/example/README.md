# Rust generator example

Build a core module for the authority-free target:

```sh
rustup target add wasm32-unknown-unknown
cargo build --manifest-path generator-plugins/Cargo.toml -p sysmvp-example-generator --target wasm32-unknown-unknown --release
```

Run it from the repository root:

```sh
cargo run -p server --bin sysmvp -- generate \
  generator-plugins/target/wasm32-unknown-unknown/release/sysmvp_example_generator.wasm \
  path/to/model.sysml \
  --output generated \
  -- target=rust
```

SysMVP loads the module directly with Wasmtime. The guest receives only the `sysmvp.query` and
`sysmvp.diagnostic` imports, and returns its generated files from the entrypoint. It does not
receive WASI filesystem, network, environment, clock, random, or subprocess imports.
