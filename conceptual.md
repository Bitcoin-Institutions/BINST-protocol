# How BINST Represents Institutions on Bitcoin

An overview for readers who know what Bitcoin is and are new to this protocol. The [book](https://bitcoin-institutions.github.io/binst-pilot-docs/) is the complete description.

*As of 23 December 2026. Pilot on test networks; not audited.*

## The idea

An institution publishes procedures and keeps a record of carrying them out. BINST places these records as follows:

| Record | Where | Why there |
|---|---|---|
| The institution | An inscription on Bitcoin | It must persist and have one controller at a time |
| Its procedures (*definitions*) | Inscriptions on Bitcoin, children of the institution | They must be attributable to it |
| Each execution (*instance*) | A contract on Citrea | It changes often and needs a program |
| Roles | Signed messages on Nostr | They must be revocable |

An inscription is a document stored in a Bitcoin transaction and associated, by the rules of the Ordinals protocol, with one satoshi. Whoever can spend the output that contains the satoshi holds the inscription.

## Who controls an institution

The holder of its inscription. Control is transferred by sending the inscription to another address. There is no registry and no administrator account.

The inscription also names a key, `admin`. It is the key declared at creation. For inscriptions made with the web application since 17 November 2026 it is not proved. It does not change when the institution is transferred.

If the holder's key is lost, control is lost. The pilot has no recovery mechanism.

## How a definition is attributed

Anyone can write "this procedure belongs to institution X". What distinguishes a genuine definition is that the transaction that created it also spent the output holding the institution, which only the holder can do. An Ordinals indexer checks this condition.

The spend is enforced by Bitcoin. The interpretation, that the spent output holds the institution, is a rule of the Ordinals protocol.

## What an execution record shows

A contract records which L2 address executed each step, when, and with what data. It accepts steps in order.

It does not check that the address was entitled to act. In the pilot **anyone can execute any step of any instance**, and anyone can create an instance that cites any definition. The record is a demonstration and has no authority.

## What reaches Bitcoin from the L2

Citrea publishes commitments to its blocks, and proofs that the blocks were executed correctly. Bitcoin stores the data and does not check it. Citrea's full nodes check it. On test networks a proof may be a placeholder.

The tools in this repository can read the commitments. They do not verify proofs.

## How to look something up

| Question | Source | Without trusting a third party |
|---|---|---|
| Does the institution exist, and who holds it? | An Ordinals indexer | Run `ord` with a Bitcoin node |
| Which definitions did it publish? | An Ordinals indexer | The same |
| What state is an instance in? | A Citrea node | Run a Citrea full node |
| Who has a role? | Nostr relays | Signatures can be checked. Whether a relay withheld a revocation cannot |

## What differs from earlier versions of this document

- Institutions have no common root inscription. Each is the root of its own tree.
- Membership is not represented by Runes. That design was not implemented.
- The inscription is not held in a vault with a delay and a committee. That policy is specified and not used.
- Instances and steps are not inscribed.
- Institutions are not mirrored on other L2s.
