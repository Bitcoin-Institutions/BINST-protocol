# BINST Metaprotocol Schema

JSON schema for Ordinals inscriptions with `metaprotocol: "binst"`.

## Envelope format

Every BINST inscription uses the Ordinals envelope:
- **Content type** (tag 1) = `application/json`
- **Metaprotocol** (tag 7) = `binst`
- **Parent** (tag 3) = parent inscription ID (provenance chain)
- **Metadata** (tag 5) = optional CBOR-encoded metadata
- **Body** = JSON matching this schema

## Entity types

| Type | Parent requirement | Purpose |
|---|---|---|
| `institution` | BINST root inscription | Institution identity and metadata |
| `process_template` | Institution inscription | Immutable process blueprint |
| `process_instance` | Process template inscription | Running execution of a template |
| `step_execution` | Process instance inscription | Record of a step execution (optional) |
| `state_digest` | Institution inscription | Periodic index linking activity to Bitcoin DA |

## Provenance hierarchy

```
BINST Root (metaprotocol: "binst", type: not set — just the root)
 └─ institution (child of root)
     ├─ process_template (child of institution)
     │   └─ process_instance (child of template)
     │       └─ step_execution (child of instance)
     └─ state_digest (child of institution)
         └─ prev_digest → previous state_digest (linked list)
```

## Schema version

`"v": 0` — pilot / testnet4. Breaking changes increment the version.

`"v": 1` — **process templates only** (`$defs/process_template_v1`), for
templates whose steps cite the BINST step catalog (`binst-steps@1`, defined in
`Bitcoin-Institutions/binst-next`: `STEPS-CATALOG.md` and
`assets/steps-catalog.v1.json`). Every other entity type is still v0 only, and
the v0 template definition is unchanged. The top-level `oneOf` routes on `v`:
`process_template` requires `v: 0`, `process_template_v1` requires `v: 1`.

A v1 template:

- cites the catalog as `catalog: { "id": "binst-steps@1", "sha256": "<hex>" }`
  (required; see below);
- has steps that are either **catalog steps** — `name`, `action_type`, `step`
  (type ID such as `nostr.zap@1`), `role` (slug), and `params` (object; may be
  left out when the type has none) — or **plain steps** with only `name` and
  `action_type`, as in v0;
- has at least one catalog step (otherwise it is a v0 template);
- keeps `name` and a v0 `action_type` on every step, so v0 readers still show
  something sensible;
- allows no other fields (`additionalProperties: false` throughout).

The schema checks the shape of `step`, `role` and `params`, not that the type
exists or that the params match it: readers that load the cited catalog
(binst-next `steps.rs`) do that.

### Catalog citation (decided 2026-12-04, S2)

A v1 template cites the catalog by **ID plus SHA-256**, not by ID alone,
because an inscription cannot change but the catalog file still can, and
`binst-steps@1` names that file.

- `sha256` is the SHA-256, lowercase hex, of the **exact bytes** of the
  catalog JSON file, with no canonicalisation (`shasum -a 256
  assets/steps-catalog.v1.json`). For binst-next `8153468` it is
  `d154e01381a683fdca7a024106a99f88251e8727a6397c7bdcaa12605392accb`.
- Byte-exact rather than canonical JSON so anyone can check it with one
  command, and so it stays valid when the catalog is inscribed: the
  inscription body is those same bytes.
- Once the catalog is inscribed (binst-next S5), templates may also give
  `catalog.inscription_id`; its body must hash to `catalog.sha256`.
- The `binst-inscription` parser also accepts the bare-ID form
  (`"catalog": "binst-steps@1"`) as `CatalogRef::Unpinned`, so bodies written
  by early binst-next builds still load, but the schema rejects it: nothing
  should be inscribed in that form.

## Files

- `binst-metaprotocol.json` — JSON Schema (2020-12)
- `examples/institution.json` — example institution inscription body
- `examples/process_template.json` — example process template (v0)
- `examples/process_template_v1.json` — example v1 process template (catalog steps)
- `examples/process_instance.json` — example process instance
- `examples/step_execution.json` — example step execution
- `examples/state_digest.json` — example state digest (DA index)

## Validating

```bash
# With ajv-cli (npm install -g ajv-cli)
ajv validate --spec=draft2020 -s binst-metaprotocol.json -d examples/institution.json
```

`cargo test -p binst-inscription --test schema` validates every example, the
Example Institution template drafts and a set of malformed v1 bodies.
