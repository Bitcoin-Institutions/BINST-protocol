# BINST Protocol

Rust implementation of the BINST metaprotocol: the JSON Schema of its inscriptions, parsers for Bitcoin and Citrea data, encoders for the contracts, and a command-line tool.

BINST records institutions and process definitions as Ordinals inscriptions on Bitcoin, and the execution of processes in contracts on an L2 (currently Citrea testnet). The [book](https://bitcoin-institutions.github.io/binst-pilot-docs/) describes the protocol, its assumptions and its limitations.

**Pilot software for test networks. Not audited.**

## Crates

| Crate | Purpose | Status |
|---|---|---|
| [`binst-inscription`](crates/binst-inscription/) | Parses envelopes and bodies, versions 0 and 1 | Implemented |
| [`binst-btc`](crates/binst-btc/) | Builds commit and reveal transactions | Implemented, with the defect described below |
| [`binst-evm`](crates/binst-evm/) | Encodes contract calls; JSON-RPC client | Implemented for `BINSTProcess` and `BINSTProcessFactory` |
| [`citrea-decoder`](crates/citrea-decoder/) | Parses Citrea's data in Bitcoin transactions | Commitments: implemented. Proofs: format used before November 2026 only |
| [`binst-decoder`](crates/binst-decoder/) | Relates L2 state differences to contract fields; compiles spending policies | Implemented for the superseded contracts only |
| [`cli`](crates/cli/) (package `citrea-scanner`) | The command `binst` | Implemented |

`binst-btc`, `binst-evm` and `binst-decoder` have a feature `wasm` for the browser. In the first two, the default feature `std` includes an HTTP client (`ureq`).

## Known limitations

1. **Position of the parent.** `binst-btc` on this branch spends the parent inscription as the second input of a child's reveal. When the reveal fee is 546 sat or more, the parent's satoshi falls into the fee and the institution is lost. The correction is commit `eefbd5b` on `wip/2026-10-local-work`. Do not use the version on `main` to publish a child at such a fee. This builder also signs the leaf with the admin key over a NUMS internal key, whereas `binst-next` uses a one-time key.
2. **Proof format.** Citrea replaced RISC Zero with SP1. On testnet, the last RISC Zero proofs are in Bitcoin block 161,766 (about 16 November 2026) and cover L2 blocks up to 33,985,925. `citrea-decoder` does not extract the output of proofs in the new format.
3. **Contracts.** `binst-decoder` has storage layouts for `Institution`, `ProcessTemplate`, `ProcessInstance` and `BINSTDeployer`. It has none for `BINSTProcess`.
4. **Chunks and method identifiers.** `citrea-decoder` expects a signature and a signer key in every transaction. Chunks and method-identifier updates have neither, so it does not parse them.
5. **No verification of proofs or signatures.** The decoders parse Citrea's payloads. They verify neither the validity proofs nor the signatures on the payloads.

## Command-line tool

```bash
cargo install --path crates/cli

binst finality --tx <L2 transaction hash>       # stage of an L2 transaction
binst factory --template <inscription id>       # instances that cite a definition
binst instance --address <instance address>     # state of an instance
binst vault --admin <x-only public key>         # single-key address declared in institution bodies
binst scan --block 127747                       # Citrea data in a block, through Bitcoin Core
binst scan --citrea-rpc https://rpc.testnet.citrea.xyz --block 127747
```

Each command accepts `--format json`.

## Metaprotocol

| Type | Parent | Status |
|---|---|---|
| `institution` | None | In use on testnet4 |
| `process_template` | `institution` | Version 0 in use on testnet4; version 1 experimental |
| `process_instance` | `process_template` | Specified; not used by the pilot |
| `step_execution` | `process_instance` | Specified; not used |
| `state_digest` | `institution` | Specified; not used |

A definition is attributed to an institution if three conditions hold: its body names the institution, its envelope names it as parent (tag 3), and its reveal transaction spends the output that carries it. The first two are declarations that anyone can make. The third requires the holder's signature. The rule is applied by Ordinals indexers and is not a rule of Bitcoin's consensus.

Schema and examples: [`schema/`](schema/).

## Spending policies

`binst-decoder::vault` compiles two kinds of output:

- `tr(H, pk(admin))`, the address that the application declares in the field `vault`;
- the policy `or(and(pk(admin), older(144)), thresh(2, pk(A), pk(B), pk(C)))`.

`H` is the point without a known private key given in BIP 341. **Neither protects an institution at present.** The inscription is held in an ordinary output of the holder's wallet. See [Spending Policies for the Inscription](https://bitcoin-institutions.github.io/binst-pilot-docs/bitcoin/taproot-vault.html).

## Contracts

| Contract | Address on Citrea testnet |
|---|---|
| `BINSTProcessFactory` | `0x6a1d2adbac8682773ed6700d2118c709c8ce5000` |
| `BINSTProcess` | One per instance |

The sources are in [`binst-pilot`](https://github.com/Bitcoin-Institutions/binst-pilot/tree/wip/2026-10-local-work/contracts/process), branch `wip/2026-10-local-work`. Any address may execute any step.

## Stages of an L2 transaction

| Stage | Meaning |
|---|---|
| Soft confirmation | Included by the sequencer |
| Committed | Covered by a commitment confirmed on Bitcoin |
| Proven | Covered by a batch proof that Citrea's full nodes accept. Bitcoin does not verify it, and test networks permit mock proofs |

## Tests

```bash
cargo test --workspace
cargo test --workspace -- --ignored     # queries Citrea testnet
```

The source contains 120 tests, of which 4 require network access: `binst-decoder` 59, `binst-evm` 22, `binst-inscription` 21, `citrea-decoder` 7, `binst-btc` 6, `citrea-scanner` 5.

## Documents

| Document | Contents |
|---|---|
| [conceptual.md](conceptual.md) | Overview for readers new to the protocol |
| [BITCOIN-IDENTITY.md](BITCOIN-IDENTITY.md) | Identity, control and provenance |
| [DECODING.md](DECODING.md) | Citrea's data on Bitcoin |
| [schema/README.md](schema/README.md) | Schema |

## Licence

MIT. See [LICENSE](LICENSE).
