# Contributing

Thanks for looking. The easiest way in is to add one component: a small Rust function with a description, search keywords, typed ports and a test.

## Set up

```sh
git clone https://github.com/sanatladkat/knotwork
cd knotwork
cargo test --workspace
```

You need a recent stable Rust toolchain. Nothing else is required.

## Add a component

1. Pick the file in `crates/knotwork-components/src/` that matches the area (`math.rs`, `lists.rs`, `vectors.rs`, `polygons.rs`, and so on).
2. Copy a nearby component. `math.rs` has the simplest ones. Each component declares an id, a plain-language description, the words people use for the task, typed inputs with defaults, and typed outputs.
3. Make the description say what the component does for someone who has never seen it, and put the everyday words for the task in the keywords. The catalog is searched by task, so this is what makes it findable.
4. Return a clear error that names the problem for bad input, never a panic.
5. Add a test in `crates/knotwork-components/tests/`. Look at the latest `stage*.rs` file for the pattern.
6. Update the component count where tests assert it: `catalog_integrity.rs`, `crates/knotwork-mcp/tests/mcp.rs` and `web/smoke.mjs`.

## Before you open a pull request

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
node web/smoke.mjs
```

All four should pass. Keep each pull request to one change.

## Good first issues

Look for the `good first issue` label. Each one names the component, the inputs and outputs, and a few cases to test.

## Ideas that are not components

Bug reports with a graph that shows the problem, confusing error messages, and examples that read well are all useful. If an error message made you guess, that is a bug worth reporting.
