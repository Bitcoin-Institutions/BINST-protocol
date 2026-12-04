# Example Institution template drafts (fixtures)

Copied verbatim from `Bitcoin-Institutions/binst-next` at `8153468`
(main after PR #2), `examples/example-institution/templates/*.json`.
Do not edit them here; re-copy when binst-next changes them.

They are drafts: `{{placeholders}}` stand for values that exist only once
the Example Institution is inscribed, and `catalog` is still the bare ID
`"binst-steps@1"`. `tests/schema.rs` fills the placeholders and shows that a
draft validates against `$defs/process_template_v1` once its `catalog` is the
pinned `{ "id", "sha256" }` form, and is rejected as it stands.

`STEPS_CATALOG_SHA256` in `tests/schema.rs` is the SHA-256 of
`assets/steps-catalog.v1.json` at the same commit:

    git show 8153468:assets/steps-catalog.v1.json | shasum -a 256
