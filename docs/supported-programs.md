# Supported instructions and approval policy

ProofBoy policy version 1 reviews **requested actions** in legacy and v0 messages. It cannot determine balances, account ownership, blockhash validity or the actual outcome of execution. Approval records a simulator event. It never produces a signature.

The [Lean registry](../lean/ProofBoy/Programs/Registry.lean) uses the full Base58 encoding of the static 32-byte program key. A valid-looking opcode sent to any other program does not inherit the original program's interpretation. Instruction positions, account indices, raw bytes and half-open byte spans remain available even for unsupported actions. Each transfer gets its own review.

## Eligible instruction forms

Each row specifies an **exact** data length and an **exact** list of account operands in order. Integers are unsigned and little-endian. W means the message requests write access and S means the key is a required signer. These are minimum permissions. The runtime may restrict writes, and a signer flag says nothing about the contents or validity of a signature slot.

| Program and operation | Data in wire order | Bytes | Ordered account operands |
| --- | --- | ---: | --- |
| System `Transfer` | `u32(2)`, `u64(lamports)` | 12 | Source W+S, destination W |
| Classic SPL `Transfer` | `u8(3)`, `u64(amount)` | 9 | Source token account W, destination token account W, authority S |
| Classic SPL `TransferChecked` | `u8(12)`, `u64(amount)`, `u8(decimals)` | 10 | Source token account W, mint, destination token account W, authority S |
| Compute Budget `SetComputeUnitLimit` | `u8(2)`, `u32(units)` | 5 | None |
| Compute Budget `SetComputeUnitPrice` | `u8(3)`, `u64(microLamports)` | 9 | None |

### System Program

Program ID `11111111111111111111111111111111`

The source comes from operand zero, which can differ from the fee payer. The review shows both raw lamports and exact SOL with nine decimal places of precision. It removes only trailing fractional zeros. For example, `02 00 00 00 80 96 98 00 00 00 00 00` requests 10,000,000 lamports, displayed as `0.01 SOL`. Self-transfers and zero amounts produce explicit warnings. Neither warning guarantees a fee-free operation.

The decoder labels and blocks creation, assignment, allocation, seed-based operations and nonce operations. Those labels identify a discriminator only. ProofBoy does not validate their remaining operands or predict their effects. The fixture builder uses the [System interface 1.0.0 transfer constructor](https://github.com/solana-program/system/blob/b5304517de4b438f4948b9f727bac41ebe2d03cf/interface/src/instruction.rs#L815) and the reference test decodes its [instruction enum](https://github.com/solana-program/system/blob/b5304517de4b438f4948b9f727bac41ebe2d03cf/interface/src/instruction.rs#L80) with bincode 1.3.3.

### Classic SPL Token

Program ID `TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA`

The simulator shows token account addresses and the signing authority separately. Authority can depend on a delegate relationship. The owner is unknown. A plain transfer shows only raw units because the message omits mint and precision. A checked transfer shows the mint, raw amount, instruction-supplied decimals and exact corresponding decimal string. The token program checks the supplied precision during execution. ProofBoy does not authenticate a token identity, ticker or the mint's on-chain state. See [Solana's token transfer guide](https://solana.com/docs/tokens/basics/transfer-tokens).

Extra signer accounts, missing authority privileges and any unexplained bytes block approval. The [SPL interface 1.0.0 unpacker](https://github.com/solana-program/token/blob/e1400276bbc590df1aaff6470c43e37a1e40c5cd/interface/src/instruction.rs#L477) can accept unused suffix bytes for both transfer forms. ProofBoy intentionally rejects these. The [differential suite](../crates/proofboy-reference/tests/differential.rs) checks this difference and the [Transfer](https://github.com/solana-program/token/blob/e1400276bbc590df1aaff6470c43e37a1e40c5cd/interface/src/instruction.rs#L964) and [TransferChecked](https://github.com/solana-program/token/blob/e1400276bbc590df1aaff6470c43e37a1e40c5cd/interface/src/instruction.rs#L1233) layouts. Approve, Revoke, SetAuthority, MintTo, Burn and CloseAccount are identifiable but blocked.

### Compute Budget

Program ID `ComputeBudget111111111111111111111111111111`

The [Compute Budget interface 2.2.2 constructors](https://github.com/anza-xyz/solana-sdk/blob/9148b5cc95b43319f3451391ec66d0086deb5cfa/compute-budget-interface/src/lib.rs#L60-L67) encode the two supported variants with no accounts. Duplicate settings of either kind block approval. Heap-frame requests, loaded-account data limits and other variants also block approval.

With exactly one decoded limit and one price, the review shows the requested priority fee upper bound in lamports. The [Lean calculation](../lean/ProofBoy/Review/Amount.lean) uses natural numbers and the [legacy and v0 ceiling rule](https://solana.com/docs/core/fees/fee-structure).

    ceil(units × microLamportsPerUnit / 1,000,000)

For [200,001 units at 5 micro-lamports each](../fixtures/valid/compute-budget.json), the product is 1,000,005 micro-lamports, so the bound is 2 lamports. The [maximum-width example](../fixtures/valid/compute-max.json) tests a result larger than a 64-bit integer. ProofBoy reports the mathematical bound on the request before any runtime limit or saturation. It leaves the total network fee unknown. A malformed or duplicate budget instruction still blocks the review even if other values can be displayed.

If either setting is absent or repeated, `priorityFeeLamports` is `"unknown"`. This conservative display rule makes no assumption about cluster defaults. In particular, the documented default price is zero, but the simulator computes a bound only from an explicit pair. A missing value alone does not block approval.

## Programs outside the approval profile

**Token-2022** uses the separate [program ID](https://docs.rs/spl-token-2022-interface/latest/src/spl_token_2022_interface/lib.rs.html) `TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb`. ProofBoy labels familiar discriminators and blocks every instruction. It has no extension parser and no Token-2022 SDK dependency. [Mint and account extensions](https://solana.com/docs/tokens/extensions) can affect fees, transfer hooks, delegates, confidentiality and amount presentation. The requested amount cannot establish a recipient's net credit.

All other programs, including associated token account creation, memos, staking and swaps, receive an unsupported review. The device shows the full program key, raw data length and hex, ordered account references and requested permissions. It makes no prediction about cross-program calls or changes to writable accounts.

## Transaction-wide decision

The [policy](../lean/ProofBoy/Review/Policy.lean) requires structural validation, at least one instruction, a selected key among the required signers, a complete account list without duplicate keys and no blockers. Every instruction must be supported. A single unknown action after an ordinary payment blocks the whole transaction. Repeated references to one account index remain valid. Distinct indices resolving to the same public key block approval.

Only static accounts and compiled-in demo pins qualify. A host-supplied table remains untrusted even when its contents exactly match a pin. Missing tables leave explicit unresolved slots. Out-of-range indices in a known table fail validation. The [wire profile](solana-wire-format.md) covers lookup order and trust assumptions. The [fixture catalog](../fixtures/README.md) lists reproducible examples with expected decisions.
