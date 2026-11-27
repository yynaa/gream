This standalone Cargo fixture compiles the generated Rust implementations and
exercises them against real Gleam JavaScript values. The library test in
`tests/unit/generated_custom_types.rs` generates its Rust source and runs it
offline in a separate target directory.

`custom.mjs` and `interface.json` were generated from `custom.gleam` in a
dependency-free Gleam project named `conversion_fixture`, using `gleam build`
and `gleam export package-interface`. The runtime prelude is shared with the
other fixtures.

The checks cover records, enum variants, positional and labelled fields, generic
types, recursive trees, Rust keyword field names, zero-field constructors,
constructors with ten arguments, invalid inputs, and types supporting only one
conversion direction.

`functions.mjs` bundles the fixture's generated `zero`, `identity`, and `pair`
functions into the runtime namespaces. The checks also call their generated Rust
wrappers to verify zero, one, and multiple arguments reach JavaScript correctly.
