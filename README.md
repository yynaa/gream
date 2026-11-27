# gream

Generate Rust bindings for Gleam packages and run their JavaScript with an embedded QuickJS runtime.

`gream` builds a Gleam project, exports its package interfaces, generates Rust types and function wrappers, and bundles its JavaScript. The generated wrappers handle argument and return value conversion.

## Requirements

- A Rust toolchain supporting edition 2024.
- `gleam` and `esbuild` available on `PATH` during the Cargo build.
- A Gleam project configured with `target = "javascript"`.

## Getting started

This example uses a Rust application alongside a local checkout of `gream`, with a Gleam project inside the application:

```text
gream/
my-app/
  Cargo.toml
  build.rs
  src/main.rs
  gleam/
    gleam.toml
    src/greetings.gleam
```

Add `gream` as both a regular dependency and a build dependency in the application's `Cargo.toml`. Generated code also references `rquickjs` directly.

```toml
[dependencies]
gream = { path = "../gream" }
rquickjs = { version = "0.14", features = ["macro"] }

[build-dependencies]
gream = { path = "../gream" }
```

Configure the Gleam package in `gleam/gleam.toml`:

```toml
name = "demo"
version = "1.0.0"
target = "javascript"
```

Define a function in `gleam/src/greetings.gleam`:

```gleam
pub fn hello(name: String) -> String {
  "Hello, " <> name <> "!"
}
```

Generate bindings from `build.rs`:

```rust
fn main() {
    gream::build_gleam_interface(
        "gleam".into(),
        &[],
        gream::GenerationConfig::default(),
    );
}
```

Include the bindings and call the function in `src/main.rs`:

```rust
gream::include_generated!("gleam");

fn main() -> Result<(), gream::RuntimeError> {
    let runtime = gream::Runtime::new(gream::include_bundle!())?;
    let greeting = gleam::demo::greetings::hello(&runtime, "Ada".to_owned())?;
    println!("{greeting}");
    Ok(())
}
```

Run the application with `cargo run`. The generated module follows the structure `<output module>::<package>::<Gleam module>`; nested Gleam module paths become nested Rust modules.

## Build behavior

`build_gleam_interface` runs `gleam build` in the supplied project directory before exporting interfaces and invoking `esbuild`. It writes `build/bundle.mjs` and `build/bundled.mjs` in the Gleam project, then writes the generated Rust file and `bundled.mjs` into Cargo's `OUT_DIR`.

The root package is always included. To generate bindings for dependency packages as well, pass their names in the second argument:

```rust
gream::build_gleam_interface(
    "gleam".into(),
    &["gleam_stdlib"],
    gream::GenerationConfig::default(),
);
```

These packages are read from the Gleam project's `build/packages` directory. Include packages whose types or functions the Rust bindings need to reference.

Build failures panic with diagnostics. Cargo rebuild instructions track the Gleam sources, configuration, manifest, and compiled JavaScript.

## Configuration

`GenerationConfig` exposes two fields:

| Field              | Purpose                                                                        | Default                                                      |
| ------------------ | ------------------------------------------------------------------------------ | ------------------------------------------------------------ |
| `out_entry_module` | Rust module name and generated filename stem; must be a valid Rust identifier. | `"gleam"`                                                    |
| `type_overrides`   | Replacement Rust items keyed by `(package, Gleam module path, type name)`.     | Overrides for standard library `Dict`, `Set`, and `Decoder`. |

To change the output module:

```rust
let config = gream::GenerationConfig {
    out_entry_module: "bindings".into(),
    ..gream::GenerationConfig::default()
};
```

Pass that configuration to `build_gleam_interface` and use `gream::include_generated!("bindings")` in the application. The macro includes `OUT_DIR/bindings.rs`, which defines the `bindings` module; invoke it at the crate root.

A type override supplies complete Rust items in the original type's module. It must preserve the original type name and generic parameters and provide the required `rquickjs::FromJs` and `IntoJs` conversions. Inserting an existing key replaces its default override.

## Runtime and types

Reuse a `Runtime` across calls to retain JavaScript state. Generated functions accept `&Runtime` as their first argument and return a Rust `Result` with `RuntimeError` for lookup, conversion, or execution failures.

For direct calls, `Runtime::call` takes a bundled module namespace, a JavaScript function name, and a tuple of arguments:

```rust
let greeting: String = runtime.call("demo__greetings", "hello", ("Ada",))?;
```

Namespaces use `<package>__<module>`, replacing `/` with `_` in the module path. Pass `()` for functions with no arguments.

Generated bindings support custom types and builtins including lists, results, tuples of two through nine elements, bit arrays, and UTF codepoints. Collection and tuple wrappers expose their Rust contents through `.0`. Gleam integers use Rust `i64`, but the JavaScript runtime preserves integers exactly only within ±(2^53 − 1).

Default standard library overrides live in `gream::overrides::gleam_stdlib`:

- `Dict<K, V>` wraps a `HashMap<K, V>`.
- `Set<A>` wraps a `HashSet<A>`.
- `Decoder<A>` holds a Gleam decoder and its captured JavaScript state. It can be cloned and passed back to its originating runtime.

Dictionary keys and set elements must use Rust equality and hashing consistent with Gleam equality. Decoders cannot be transferred between JavaScript runtimes.

Function types are unsupported. Functions with unsupported parameter or return types are omitted, as are unsupported custom types and types depending on them. Type overrides can provide implementations for otherwise unsupported types.

## Development

```sh
cargo test --offline
cargo doc --offline --no-deps
```

Offline commands require dependencies to be cached locally. The tests include a separate Cargo fixture that compiles generated bindings and exercises conversions and function calls against Gleam JavaScript.
