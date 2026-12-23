# BINST Metaprotocol Schema

JSON schema for Ordinals inscriptions with `metaprotocol: "binst"`.

## Envelope format

Every BINST inscription uses the Ordinals envelope:
- **Content type** (tag 1) = `application/json`
- **Metaprotocol** (tag 7) = `binst`
- **Parent** (tag 3) = parent inscription ID, for children only
- **Metadata** (tag 5) = optional CBOR-encoded metadata. No BINST tool writes it
- **Body** = JSON matching this schema

## Entity types

| Type | Parent | Purpose | Status |
|---|---|---|---|
| `institution` | None | Identity and description of an institution | In use |
| `process_template` | Institution | Ordered steps of a procedure | Version 0 in use; version 1 experimental |
| `process_instance` | Process template | Record of an execution | Specified, not used |
| `step_execution` | Process instance | Record of a step | Specified, not used |
| `state_digest` | Institution | Index of L2 activity over a range of blocks | Specified, not used |

In the pilot, executions are recorded by contracts on the L2. The last
three types are not used. A script in `binst-pilot` can print the `ord` command
for a `process_instance`.

## Hierarchy

```
institution                      no parent
 ├─ process_template             child of the institution
 │   └─ process_instance         child of the template
 │       └─ step_execution       child of the instance
 └─ state_digest                 child of the institution
     └─ prev_digest              refers to the previous digest
```

There is no inscription above the institution. Earlier versions of this file
described a common BINST root, which was not implemented.

## Remarks on fields

- `admin` declares a key at creation. It is not proved by the inscription, and it
  does not change when the institution is transferred. The controlling key is
  that of the output which carries the inscription.
- `citrea_contract` refers to the superseded contracts that represented
  institutions and templates on the L2.
- `membership_rune` belongs to an earlier design. No tool sets it.
- **Known discrepancy.** binst-next writes a field `vault` in the body of an
  institution. The schema does not define it and sets
  `additionalProperties: false`, so such bodies fail validation. The parser in
  `binst-inscription` accepts them. The resolution is an open question.

## Schema version

`"v": 0`: pilot on testnet4. A change that would mislead an existing reader increments the version.

`"v": 1`: **process templates only** (`$defs/process_template_v1`), for
templates whose steps cite the BINST step catalog (`binst-steps@1`, defined in
`Bitcoin-Institutions/binst-next`: `STEPS-CATALOG.md` and
`assets/steps-catalog.v1.json`). Every other entity type is still v0 only, and
the v0 template definition is unchanged. The top-level `oneOf` routes on `v`:
`process_template` requires `v: 0`, `process_template_v1` requires `v: 1`.

A v1 template:

- cites the catalog as `catalog: { "id": "binst-steps@1", "sha256": "<hex>" }`
  (required; see below);
- has steps that are either **catalog steps**, with `name`, `action_type`, `step`
  (type ID such as `nostr.zap@1`), `role` (slug) and `params` (object; may be
  left out when the type has none), or **plain steps** with only `name` and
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
