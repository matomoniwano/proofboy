# ProofBoy fixture catalog

Regenerate from the repository root with `cargo run -p proofboy-fixtures`. The SDK compiles the instructions, orders accounts and serializes the messages and envelopes. Negative cases modify those inputs or their transport fields.

These are synthetic requests. No account state, signatures, balances, token ownership or blockhash freshness have been verified. Even eligible examples can fail during execution. A blocked request has an inspectable review, an invalid request fails parsing or validation, and a transport error fails before review.

| Request | Expected | Purpose |
|---|---|---|
| [one-lamport](valid/one-lamport.json) | Eligible | Smallest nonzero SOL amount. |
| [one-sol](valid/one-sol.json) | Eligible | One whole SOL. |
| [legacy-sol-transfer](valid/legacy-sol-transfer.json) | Eligible | 1.25 SOL for the default demo. |
| [zero-transfer](valid/zero-transfer.json) | Eligible | Zero SOL is still an instruction. |
| [maximum-u64](valid/maximum-u64.json) | Eligible | Largest unsigned amount, without a balance assumption. |
| [different-fee-payer](valid/different-fee-payer.json) | Eligible | The second signer is the transfer source. |
| [multiple-transfers](valid/multiple-transfers.json) | Eligible | Two payments with different recipients. |
| [self-transfer](valid/self-transfer.json) | Eligible | The same index appears twice, with no distinct recipient. |
| [spl-transfer](valid/spl-transfer.json) | Eligible | Unchecked transfer without mint or precision. |
| [spl-checked](valid/spl-checked.json) | Eligible | Instruction-supplied decimals, unverified token accounts. |
| [spl-checked-six](valid/spl-checked-six.json) | Eligible | Instruction-supplied decimals, unverified token accounts. |
| [spl-checked-nine](valid/spl-checked-nine.json) | Eligible | Instruction-supplied decimals, unverified token accounts. |
| [spl-checked-max-decimals](valid/spl-checked-max-decimals.json) | Eligible | Instruction-supplied decimals, unverified token accounts. |
| [v0-no-lookups](valid/v0-no-lookups.json) | Eligible | Versioned message without any tables. |
| [v0-writable](valid/v0-writable.json) | Eligible | Writable recipient from pinned table 90. |
| [v0-multiple-lookups](valid/v0-multiple-lookups.json) | Eligible | One recipient per pinned table. |
| [v0-mixed-lookups](valid/v0-mixed-lookups.json) | Eligible | Both tables supply writable token accounts and readonly mints. |
| [compute-budget](valid/compute-budget.json) | Eligible | 200,001 units at 5 micro-lamports each round up to 2 lamports. |
| [compute-price-only](valid/compute-price-only.json) | Eligible | The unit limit and fee bound are unknown. |
| [compute-max](valid/compute-max.json) | Eligible | Requested upper bound exceeds u64. Network caps and runtime fees may differ. |
| [partially-signed](valid/partially-signed.json) | Eligible | One synthetic nonzero slot and one empty slot. Neither is verified. |
| [legacy-message](valid/legacy-message.json) | Eligible | Explicit message-only input without signature slots. |
| [v0-message](valid/v0-message.json) | Eligible | Explicit message-only input without signature slots. |
| [empty](invalid/empty.json) | Invalid | Empty serialized transaction. |
| [truncated-signature](invalid/truncated-signature.json) | Invalid | One incomplete slot. |
| [truncated-key](invalid/truncated-key.json) | Invalid | First static key is incomplete. |
| [truncated-blockhash](invalid/truncated-blockhash.json) | Invalid | Missing the last blockhash byte. |
| [unsupported-v1-envelope](invalid/unsupported-v1-envelope.json) | Invalid | Distinct version 1 envelope prefix. |
| [truncated-shortvec](invalid/truncated-shortvec.json) | Invalid | Continuation without the next byte. |
| [overflow-shortvec](invalid/overflow-shortvec.json) | Invalid | Third byte out of range. |
| [overlong-shortvec](invalid/overlong-shortvec.json) | Invalid | Continuation past three bytes. |
| [alias-shortvec](invalid/alias-shortvec.json) | Invalid | Noncanonical number of keys. |
| [excessive-vector-length](invalid/excessive-vector-length.json) | Invalid | 65,535 declared static accounts. |
| [trailing-bytes](invalid/trailing-bytes.json) | Invalid | One trailing byte after a valid message. |
| [invalid-signature-count](invalid/invalid-signature-count.json) | Invalid | Two complete slots for a one-signer message. |
| [unsupported-version](invalid/unsupported-version.json) | Invalid | Unsupported message version inside envelope. |
| [invalid-header](invalid/invalid-header.json) | Invalid | Payer cannot be readonly. |
| [invalid-unsigned-header](invalid/invalid-unsigned-header.json) | Invalid | Too many readonly unsigned keys. |
| [invalid-program-index](invalid/invalid-program-index.json) | Invalid | Program index out of bounds. |
| [payer-as-program](invalid/payer-as-program.json) | Invalid | Program index cannot be zero. |
| [invalid-account-index](invalid/invalid-account-index.json) | Invalid | Destination index out of bounds. |
| [oversized](invalid/oversized.json) | TransportError | 1,233 bytes in the explicit transaction envelope. |
| [oversized-implied-envelope](invalid/oversized-implied-envelope.json) | Invalid | 1,168 message bytes plus 65 bytes of required envelope. |
| [empty-lookup](invalid/empty-lookup.json) | Invalid | A lookup must reference at least one index. |
| [invalid-lookup-index](invalid/invalid-lookup-index.json) | Invalid | Index out of range in a pinned table. |
| [loaded-program](invalid/loaded-program.json) | Invalid | Program ID may only refer to a static key. |
| [excessive-account-space](invalid/excessive-account-space.json) | Invalid | Two static keys plus 255 loaded keys exceed 256. |
| [incorrect-discriminator](invalid/incorrect-discriminator.json) | Blocked | Unsupported System opcode. |
| [incorrect-data-length](invalid/incorrect-data-length.json) | Blocked | Incomplete transfer amount in otherwise valid instruction. |
| [extra-transfer-account](invalid/extra-transfer-account.json) | Blocked | Strict transfer profile requires exactly two accounts. |
| [readonly-destination](invalid/readonly-destination.json) | Blocked | Destination lacks write permission. |
| [fake-system-program](adversarial/fake-system-program.json) | Blocked | Correct transfer data with a different program ID. |
| [malicious-hidden-instruction](adversarial/malicious-hidden-instruction.json) | Blocked | A valid payment followed by a lookalike program. |
| [hidden-authority-change](adversarial/hidden-authority-change.json) | Blocked | A payment followed by SPL SetAuthority. |
| [hidden-second-transfer](adversarial/hidden-second-transfer.json) | Eligible | Two supported payments require two separate reviews. |
| [large-token-amount](adversarial/large-token-amount.json) | Eligible | One more than 2^53. Preserve all digits. |
| [similar-recipients](adversarial/similar-recipients.json) | Eligible | Only the middle of the two addresses differs. |
| [repeated-references](adversarial/repeated-references.json) | Eligible | Same token account in source and destination positions. |
| [token-2022](adversarial/token-2022.json) | Blocked | TransferChecked layout cannot reveal extension behavior from account state. |
| [token-multisig](adversarial/token-multisig.json) | Blocked | Extra signer accounts fall outside the single-authority profile. |
| [duplicate-budget](adversarial/duplicate-budget.json) | Blocked | Competing requested limits. |
| [empty-instruction-list](adversarial/empty-instruction-list.json) | Blocked | No action to authorize. |
| [unsigned-source](adversarial/unsigned-source.json) | Blocked | Writable source is not a required signer. |
| [replaced-payment](adversarial/replaced-payment.json) | Eligible | New bytes after the default demo require a fresh review. A stale response must fail. |
| [duplicate-key](adversarial/duplicate-key.json) | Blocked | Two list entries contain the same public key. |
| [different-signer](adversarial/different-signer.json) | Blocked | Device key absent from required signers. |
| [spoofed-metadata](adversarial/spoofed-metadata.json) | TransportError | Reject a host-supplied ticker and false precision. |
| [unresolved-lookup](adversarial/unresolved-lookup.json) | Blocked | Table is neither pinned nor supplied. |
| [lookup-substitution](adversarial/lookup-substitution.json) | Blocked | Untrusted table shadows a local pin and substitutes a new recipient. |
| [fake-trust-flag](adversarial/fake-trust-flag.json) | TransportError | A host trust flag has no authority. |
