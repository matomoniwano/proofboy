# Solana wire profile

ProofBoy reads the serialized bytes directly. The caller must set `inputType` to `transaction` or `message`. The parser never retries an input under the other interpretation. Both entry points accept legacy and v0 messages. Neither accepts Solana off-chain messages or v1.

## Framing and byte provenance

An offset counts bytes in the selected input, beginning at zero. All spans use an inclusive start and an exclusive stop. A hex character pair represents one byte. JSON field positions and Base58 string lengths never enter the offset calculation.

| Layer | Fields in byte order |
| --- | --- |
| Transaction | compact-u16 slot count, one 64-byte slot per requested signature, then the message |
| Legacy message | three-byte header, vector of 32-byte static keys, 32-byte recent blockhash, vector of compiled instructions |
| v0 message | byte `80` (hex), legacy body, vector of lookup entries, including a length byte when empty |
| Compiled instruction | one-byte program index, vector of one-byte account indices, vector of raw data bytes |
| Lookup entry | 32-byte table key, vector of writable one-byte indices, vector of readonly one-byte indices |

Every vector starts with a canonical compact-u16 **element count**. The instruction data vector therefore counts bytes. The legacy first header byte has its high bit clear. A message starting with any byte greater than `80` hex fails. The [Solana version guide](https://solana.com/docs/core/transactions/versioned-transactions) describes a distinct v1 envelope with `81` hex at transaction byte zero and signatures at the end. The [pinned message implementation](https://docs.rs/solana-message/2.4.0/src/solana_message/versions/mod.rs.html) predates that envelope. ProofBoy explicitly refuses its marker before decoding signature counts. A packet beyond the supported byte budget can fail the size check first.

Both supported formats are subject to the [1,232-byte packet limit](https://solana.com/docs/core/transactions/transaction-structure). Signature counts fitting this budget always use a single byte. For full input, slot `i` starts at `1 + 64*i`, and the message starts at `1 + 64*slotCount`. The actual slot count must equal the required signature count. Zero-filled slots and other 64-byte values are **unverified**. For bare messages, slot count is zero, message offset is zero and the size test includes the missing `1 + 64*requiredSignatures` bytes. The parser retains the original input, each present slot and the exact suffix beginning at the message offset, including any v0 prefix. This suffix is the only candidate signing payload. See the [versioned transaction source](https://docs.rs/solana-transaction/2.2.3/src/solana_transaction/versioned/mod.rs.html).

For example, a one-signature legacy transfer using three static keys has the following spans when its instruction uses two accounts and 12 data bytes.

| Span | Contents |
| --- | --- |
| `[0,1)` | Signature count |
| `[1,65)` | Signature slot 0 |
| `[65,68)` | Header |
| `[68,165)` | Count and three keys |
| `[165,197)` | Blockhash |
| `[197,198)` | Instruction count |
| `[198,215)` | Program index, account count, two indices, length and data |

The same instruction occupies `[133,150)` in the bare message. `ProofBoy.Tests.Wire` exercises framing and the exact size boundary. The blockhash is displayed in full Base58. Its lifetime, network and validity are unknown offline.

## Lengths and resource limits

The low seven bits of each compact-u16 byte contribute successive little-endian base-128 digits. Bit 7 means another group follows. A one-byte encoding covers 0 through 127. For two bytes the second must end the encoding with a nonzero group. For three bytes the first two must continue and the last must be 1, 2 or 3. A missing terminal byte, overlong representation, continuation past byte three or value above 65,535 fails. The Lean decoder groups invalid third-byte continuations and excess value bits under `INTEGER_OVERFLOW`. The [SDK visitor](https://docs.rs/solana-short-vec/2.2.1/src/solana_short_vec/lib.rs.html) has separate diagnostics.

The bridge bounds the hex payload before byte conversion. The cursor checks each requested span before taking a slice. Array readers check a positive minimum element width against remaining bytes before traversal. Each instruction costs at least three bytes and each lookup consumes at least 34 bytes before its mandatory nonempty index set. Length arithmetic uses Lean `Nat`. No allocation is sized from a declared large count before checking available input. Every successful public parse consumes the entire selected input. Structural error offsets point to the failing field or enclosing instruction, lookup or header. Region-level diagnostics may report a missing vector at the beginning of its data.

This is a desktop implementation. Linked lists, repeated cursor drops and repeated account indexing can require quadratic work within the packet cap. The cap bounds the workload. It does not establish a microcontroller memory or stack budget.

## Accounts and instruction references

Let `R`, `S` and `U` be the header's required signatures, readonly signers and readonly unsigned accounts. For `N` static keys the checks are `R > 0`, `S < R` and `R + U ≤ N`. Requested permissions follow the [SDK's static index rules](https://docs.rs/solana-message/2.4.0/src/solana_message/versions/v0/loaded.rs.html).

| Static index interval | Signer | Writable |
| --- | --- | --- |
| `[0, R−S)` | yes | yes |
| `[R−S, R)` | yes | no |
| `[R, N−U)` | no | yes |
| `[N−U, N)` | no | no |

Index zero is the writable fee payer. An instruction's source and authority are derived from its own ordered account positions. The runtime can further restrict writes, for instance to reserved keys or invoked programs. ProofBoy reports message permissions and does not check the payer's balance, program ownership or rent status.

In [legacy](https://docs.rs/solana-message/2.4.0/src/solana_message/legacy.rs.html) and [v0](https://docs.rs/solana-message/2.4.0/src/solana_message/versions/v0/mod.rs.html), each program index is in `[1,N)`. Each [compiled instruction](https://docs.rs/solana-message/2.4.0/src/solana_message/compiled_instruction.rs.html) preserves instruction order, repeated indices, every data byte and its source span. Account indices use the combined key list. Its maximum of 256 entries follows from the one-byte index space. Network-specific lock, instruction and runtime limits can be lower. Structural success makes no prediction about execution.

## v0 lookup resolution

A transaction can omit all lookup entries. Each present entry must request at least one address. ProofBoy flattens writable requests in table order, preserving their internal order, then does the same for readonly requests. It appends both groups to the static keys. For requests `W=[D,E], R=[F]` and `W=[G], R=[H,I]` the loaded suffix is `D E G F H I`. Loaded keys are never signers. See [AccountKeys](https://docs.rs/solana-message/2.4.0/src/solana_message/account_keys.rs.html).

| Origin | Treatment |
| --- | --- |
| `staticKey` | Present in the original message |
| `pinnedDemo` | Public constants compiled into the simulator, accepted for mock review only |
| `untrusted` | Host-provided table, including a supplied copy of any pin, blocks approval |
| `unresolved` | Missing table, preserves table key, table index and position with no invented public key, blocks approval |

The two demonstration table keys contain 32 copies of decimal byte 90 and 91 respectively. The first table's four addresses contain 32 copies each of 30, 31, 32 and 33. The second uses 40, 41, 42 and 43. These samples have no claim to on-chain identity. A host table always takes precedence for inspection, including when its identifier collides with a pin. No host field can elevate its provenance. Any index outside a known table fails resolution. Duplicate resolved addresses block approval independently of repeated references inside an instruction.

Before production use, a device would need a trusted cluster identity and independently authenticated account snapshots tied to a finalized chain context. One possible design uses a device-pinned attestation key, a signed snapshot covering cluster, slot, bank identity, table key, owner, complete table state and expiration, plus rollback protection. This adds a trusted attestation service. A stronger alternative needs a verified proof system anchored to trusted consensus state. Ordinary host RPC responses provide neither guarantee.

A future resolver must verify the lookup program owner and table state, enforce the active address prefix and reject stale or ambiguous contexts. Newly appended entries are unavailable in their extension slot. The previous prefix remains usable then. During deactivation a table can still supply addresses while the deactivation slot remains recent in slot hashes. Once it ages out, loading must fail. Do not estimate readiness or expiry from a wall clock. Relevant sources are the [Solana lookup table lifecycle](https://github.com/solana-foundation/developer-content/blob/main/content/courses/program-optimization/lookup-tables.md), [lookup table state API](https://docs.rs/solana-address-lookup-table-interface/latest/solana_address_lookup_table_interface/state/index.html) and [Agave account loader](https://github.com/anza-xyz/agave/blob/master/accounts-db/src/accounts.rs). The simulator performs no network or lifecycle validation.

## Wallet-specific acceptance

The reference crate uses the versions pinned in [its manifest](../crates/proofboy-reference/Cargo.toml) and [Cargo.lock](../Cargo.lock). SDK deserialization alone does not establish that a request is safe to present. ProofBoy also requires full consumption, a bounded implied envelope, resolved trustworthy addresses, unique keys, a selected required signer and an explicit interpretation for every instruction. The instruction allowlist checks exact data lengths, account arity and requested permissions. For example the [classic SPL unpacker](https://docs.rs/spl-token-interface/1.0.0/src/spl_token_interface/instruction.rs.html) can consume the recognized fields while leaving unused bytes. ProofBoy blocks such an instruction. It also declines multisignature token operations even when the reference library supports their serialization. See [supported programs](supported-programs.md) for the review scope.
