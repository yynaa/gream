`prelude.mjs` is a snapshot of `domain/build/dev/javascript/prelude.mjs`.
The builtin conversion tests load it as a JavaScript module so they exercise
Gleam's actual classes, methods, and instance checks rather than mock objects.
Refresh the snapshot when upgrading the project's Gleam runtime.

`gleam_stdlib/` contains the generated dictionary modules and their dependencies,
copied from `domain/build/dev/javascript/gleam_stdlib/`. Dictionary conversion
tests load these modules together with the prelude snapshot.

`gleam_stdlib/set.mjs` is a bundle of the generated set API's `new$`, `from_list`,
`to_list`, `size`, `contains`, and `insert` exports. Its prelude import is external
so set tests share the same runtime classes as the other fixtures. It was built
with esbuild's `--bundle --format=esm --external:*/prelude.mjs` options from the
local generated `gleam/set.mjs` module.

`decoder.mjs` bundles the actual generated dynamic decoder implementation with
its prelude, primitive decoders, `run`, `list`, `at`, and `success`, plus small
test functions that expose and compose them. It exports the namespaces expected
by `Runtime::new`, so decoder tests exercise persistent handles through the real
runtime, including runtime ownership and cross-runtime rejection.
