# Identity, Control and Provenance

This document specifies how BINST entities are identified, controlled and attributed on Bitcoin. The code in this repository and the JSON Schema refer to it. Definitions of terms and a threat model are in the [book](https://bitcoin-institutions.github.io/binst-pilot-docs/protocol/glossary.html).

*As of 23 December 2026.*

## 1. Identity

An entity is identified by its inscription ID, `<txid>i<n>`: the reveal transaction and the position of the inscription in it. The identifier does not change when the inscription moves.

| Entity | Identified by | Parent |
|---|---|---|
| Institution | Inscription ID | None |
| Process definition (`process_template`) | Inscription ID | The institution |
| Instance | Contract address and chain ID | Cites the definition's inscription ID |

There is no BINST root inscription.

Names are not unique. The key in `admin` is not an identifier: one key may appear in several institutions.

## 2. Envelope

| Tag | Content |
|---|---|
| 1 | `application/json` |
| 7 | `binst` |
| 3 | For a child: the parent's inscription ID, as the transaction ID in little-endian byte order followed by the index in little-endian order without trailing zero bytes |
| 0 | Separator, followed by the body |

The body follows [`schema/binst-metaprotocol.json`](schema/binst-metaprotocol.json).

```json
{
  "v": 0,
  "type": "institution",
  "name": "Example Institution",
  "admin": "a3f4b2c1d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b1c2d3e4f5a6b7c8d9e0f1a2"
}
```

## 3. Control

**Rule.** The holder of an institution is the party able to spend the output that carries its inscription.

**Consequences.**

- A transfer of the output is a transfer of the institution.
- `admin` declares the key at creation. It is neither proved nor updated. A program that needs the controlling key must read the current output.
- Outputs that carry definitions give their holders no authority over the institution.

**Limits.** The holder controls the publication of definitions and the designation of an issuer key for roles. The holder does not control instances. The contract accepts a step from any address.

## 4. Provenance

**Rule.** An inscription *D* is a verified child of *I* if

1. its body contains `institution_id` equal to the ID of *I*;
2. its envelope names *I* in tag 3;
3. its reveal transaction spends the output that carries *I*.

Conditions 1 and 2 are declarations. Condition 3 requires a signature by the holder. The Ordinals protocol recognises a parent when conditions 2 and 3 hold.

The rule establishes that the holder *at the time of the reveal* authorised the transaction.

## 5. Transactions

A child's reveal must preserve the parent's satoshi. Since satoshis are assigned to outputs in the order of inputs, and the fee takes the last ones:

```text
input  0   output carrying the parent          output 0   the parent's full value, to the holder
input  1   commit output                       output 1   546 sat, carrying the child
```

The opposite order loses the parent when the reveal fee is 546 sat or more. `binst-btc` used it until October 2026. A test now checks the order for fee rates from 1 to 50 sat/vB.

In `binst-next`, the commit output is locked to a key that is generated for one inscription, so the reveal is not signed by the key in `admin`. `binst-btc` uses the earlier layout, in which the leaf contains the admin key and the internal key is `H`.

## 6. Custody

An inscription is held in an ordinary Taproot output of the holder's wallet. A wallet that is unaware of inscriptions can spend it. If the key is lost there is no recovery.

A policy with a delayed path for one key and an immediate path for two of three others is specified and compiled by `binst-decoder::vault`:

```text
or( and( pk(admin), older(144) ), thresh( 2, pk(A), pk(B), pk(C) ) )
```

It is not used. Two of its properties are frequently misunderstood. The delay is measured from the confirmation of the output and gives no warning of a spend. And because each definition spends the institution's output, the policy would limit the holder acting alone to one publication per 144 blocks.

## 7. Roles

Roles are statements signed by a Nostr key. The holder designates the key with a BIP-322 signature, which ceases to be valid for this purpose when the institution is transferred. The format is described in [Membership and Roles](https://bitcoin-institutions.github.io/binst-pilot-docs/protocol/flow-membership.html).

The field `membership_rune` belongs to an earlier design, in which membership was a balance of a Rune. No tool uses it.

## 8. The `BitcoinIdentity` type

```rust
pub struct BitcoinIdentity {
    pub bitcoin_pubkey: [u8; 32],            // the declared admin key
    pub inscription_id: Option<String>,      // the entity's identifier
    pub membership_rune_id: Option<String>,  // superseded
    pub evm_address: Option<[u8; 20]>,       // associated L2 address, not proved
    pub derivation_hint: Option<String>,     // BIP-32 path, for the owner's use
}
```

The type records declared associations. It does not contain the current holder.

## 9. Cross-chain state synchronization

Not implemented. The rule in force is that an instance is created, executed and completed on one network. Institutions and definitions need no synchronisation, because they are recorded on Bitcoin. Options for reading execution state from another network, and a draft for handing the right to write from one network to another, are discussed in [State Across Several L2s](https://bitcoin-institutions.github.io/binst-pilot-docs/protocol/cross-chain.html). The draft has not been adopted.

**Proposal for the draft.** One network may write to an instance at a time. The holder of the instance's inscription names it with an `l2_registration` that spends the output carrying that inscription. The output can be spent once, so two networks cannot both be named for one turn. Each step is signed for one network, one turn and one position, and is invalid elsewhere. Contracts on the other networks accept state signed by the institution's key, for reading only.

The proposal does not exclude every repetition. A contract cannot observe that the output was spent until someone proves it. If a network reverts blocks after a hand-over, a new signature for the earlier turn could repeat a step there. Signers must therefore stop signing for a turn before the output is spent.

The format is in [`schema/README.md`](schema/README.md#l2-registration-proposed-not-adopted). The contracts and tests are on the branch `feat/l2-registration-handover` of `binst-pilot`. They were tested on simulated networks only and have not been audited.

## Superseded parts

Earlier versions of this document described a common root inscription, Runes for membership, an inscription held in a vault, updates by reinscription, contracts representing institutions on the L2, and mirrors on other L2s. None of these describes the current protocol. The text is available in the history of this file.
