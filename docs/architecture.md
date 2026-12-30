# From bytes to a mock approval

The only interpreter used during review is the Lean executable. The Rust SDK serves as an independent test oracle. Neither SDK crate is in the simulator dependency graph.

```text
Request file → bounded Rust reader → one Lean subprocess
    → Request → Cursor → Transaction → Validated
    → Resolved → ResolvedInstruction → Effect
    → indexed ReviewedInstruction → Review.eligible
    → JSON → Rust envelope and consistency checks
    → mandatory display pages → arm → confirm → mock event
                            ↘ reject / invalidate / cancel
```

| Boundary | Implementation | Invariant or failure mode |
|---|---|---|
| Input | [Rust transport](../crates/proofboy-bridge/src/transport.rs), [Lean request](../lean/ProofBoy/Bridge/Request.lean) | Reject unknown fields, oversized frames, ambiguous type, malformed hex, invalid public keys and foreign trust labels. |
| Bytes | [Core](../lean/ProofBoy/Core) | A cursor carries its bounds proof. Fixed-width reads check the length. Vector counts are limited before iteration and short vectors are canonical. |
| Wire | [Transaction](../lean/ProofBoy/Solana/Transaction.lean), [Types](../lean/ProofBoy/Solana/Types.lean) | A successful parse produces a validation witness. The original input and the exact message suffix survive separately. |
| Keys | [Wire](../lean/ProofBoy/Solana/Wire.lean) | Static permissions come from the header. Loaded keys preserve their lookup origin. Unknown entries retain position with an empty key and unresolved status. |
| Instructions | [Registry](../lean/ProofBoy/Programs/Registry.lean) | Program identity is the Base58 representation of a full static key. Operand order, repeats, permissions, instruction spans and bytes survive interpretation. |
| Review | [Interpreter](../lean/ProofBoy/Review/Interpreter.lean), [Amount](../lean/ProofBoy/Review/Amount.lean), [Policy](../lean/ProofBoy/Review/Policy.lean) | Map every instruction to one action with an index and origin. Eligibility requires a nonempty ordered list, required signer, trusted addresses, supported actions and no blockers. |
| Output | [Response](../lean/ProofBoy/Bridge/Response.lean), [Rust validation](../crates/proofboy-bridge/src/validation.rs) | Check identity, message bytes, account roles and presentation consistency. Missing or inconsistent data terminates the review. Rust cannot promote a negative decision. |
| Device | [Simulator](../crates/proofboy-simulator/src) | The active session owns a snapshot and a cursor over pages. Final confirmation consumes the session. Only a mock event can result. |

## Tracing a payment

For the [legacy example](../fixtures/valid/legacy-sol-transfer.json), bytes 0 through 64 contain a compact count of one and a blank 64-byte signature slot. The message starts at offset 65. Instruction zero occupies the half-open range [198, 215). Its program index 2 selects the all-zero System Program public key. Operands 0 and 1 select a writable signer and a writable destination. The 12 data bytes are `02000000807c814a00000000`. The final eight encode 1,250,000,000 lamports. The [review transcript](demos/legacy-sol-transfer.txt) shows the numeric value, each full key, the program, the account flags and those same bytes.

For a loaded destination the trace continues via that combined account position to a table key, a byte index, a writable/readonly category and explicit provenance. The two [demo tables](solana-wire-format.md) are local constants. Every host-supplied replacement used for resolution blocks approval.

## JSON protocol v1

The [request](../schemas/review-request.schema.json) and [response](../schemas/review-response.schema.json) schemas describe object shapes. Enforced cross-field checks include Base58 decoding to 32 bytes, distinct host table identifiers, matching counts, integer ranges, permissions and exact payload correspondence. A schema validator alone cannot certify eligibility.

One fresh child reads one UTF-8 object through EOF and writes one compact JSON line. Never multiplex sessions through one process. The reader caps the frame at 65,536 bytes and the writer at 1,048,576 bytes. The Rust caller uses a 10-second deadline. Lean restricts direct input to unescaped ASCII strings, depth at most four and a single numeric digit for schema version. This prevents deep nesting and exponent processing in the library JSON parser. Rust serializes its typed request into this profile. Unknown fields and duplicate properties cannot grant trust. There are at most 32 host tables and 256 entries per table, subject to the frame cap.

- The caller chooses `transaction` or `message` and supplies hex. No inference or RPC summaries. Public keys use Base58. The cluster string is an unverified label. Monetary integers cross the boundary as canonical decimal strings. Counts, byte indices, units and precision are bounded JSON integers.
- On success, `messageHex` acts as a lossless message identifier. The result includes the selected input type, version, original offsets, unverified signature slot positions, blockhash, keys, provenance, instruction spans, role-specific fields, warnings and blockers. `signatureCount` counts actual slots. A message-only input has zero slots and a nonzero required signer count.
- `status=ok` means a review exists. Only `approvalEligible=true` allows the final prompt. Unsupported instructions can be inspected with a negative decision. `status=error` includes a code, field, offset, expected and actual values. Zeroes stand in for non-applicable length fields. An unreadable request may have an empty response ID and is never eligible.
- Only the simulator's session chooses a local request ID. The bridge compares it with the echoed ID. The session retains input bytes, selected public key, network label, policy version and resolved provenance. Changing the request between steps invalidates it. The mock event uses the stored original payload suffix, including the v0 prefix. A real implementation would sign only that suffix, while independently authenticating and binding the other fields.

## Implementation limits

Packet length is at most 1,232 bytes including implied slots. Lean uses total functions and arbitrary-precision naturals over packet-bounded inputs. Permission lookups on lists and duplicate detection can be quadratic over at most 256 keys. Several review projections recompute their small input lists. The simulator materializes all pages. These choices simplify auditing on a desktop. An embedded port needs measured stack and heap bounds and should stream pages from an immutable review. See [hardware options](hardware-integration.md).
