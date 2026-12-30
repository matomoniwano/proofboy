# Threat model

## Assets and adversary

The protected decision is whether to authorize a particular serialized message for a selected key after reviewing the requested actions. Today the only asset is the integrity of a simulated event. There is no private key, secret seed, usable signature, RPC submission or production wallet mode.

Assume an adversary can control transaction bytes, labels, files, program selection, account state, lookup replies, transaction timing and any incoming transport. In a physical product also assume arbitrary behavior from the host wallet, game FPGA, cartridges and communication controller. The desktop demonstration trusts its own installed binaries, operating system, terminal and keyboard. A malicious process with equivalent access can replace these components or fake the UI. The desktop cannot establish a hardware trust boundary.

## Current defenses and remaining exposure

| Attack or failure | Defense exercised in this milestone | Residual risk or next requirement |
|---|---|---|
| Host claims a different payment | Ignore descriptions, require raw bytes, derive each effect in Lean. Reject unsolicited metadata. | Independent human comparison with the intended address is still required. |
| Replace transaction after review | Snapshot every request, compare before every step, consume a single-use review. Use the original bytes held in memory. | Changes that occur and revert between reads cannot replace the stored message. A real signer needs protected session storage. |
| Replay a stale reply or approval | Fresh child pipes, local ID, check echoed context and message, irrevocably close on cancellation or decision. | Identifiers are process-local. Use a device nonce and anti-replay mechanism in production. |
| Crash, hang, malformed response | Bound pipe reads, enforce timeout, reject abnormal exit, invalid JSON, missing fields and mismatches. | Trusted local code remains necessary. A compromised interpreter can lie about effects. |
| Fake System Program | Match exact static program ID plus layout, arity and required permissions. | Depends on correct Base58 and known program behavior. No code provenance check. |
| Hidden second instruction | Preserve index and order, require all pages. Show blocked status even on valid payment pages. | A rushed person may skip reading. Hardware needs reliable debouncing and human-factors testing. |
| Unknown call or unsupported extension | Preserve raw bytes, operands, program and permissions. Block the entire review. | No arbitrary program simulation, CPI prediction, hook analysis or net-credit guarantee. |
| Lookup substitution or missing key | Pin two demo tables. Host replacements always lose eligibility. Missing keys retain their positions. | Pins do not authenticate a chain. Verify cluster, account owner, state, slot and lifecycle before real use. |
| Duplicate key or repeated account | Block duplicated resolved keys. Preserve repeated operands. Explicitly label self-transfers. | Runtime restrictions may differ from requested permissions. |
| Misleading ticker, precision or owner | Show raw amount, authority and token accounts. Only a checked instruction supplies mint and decimals. Reject extra metadata. | No authenticated token identity, owner or mint state. Delegation can change authorization. |
| Integer overflow or misleading rounding | Bounded integer layouts, Lean natural arithmetic, canonical strings and a proved ceiling for the requested priority fee. | Total fee is unknown. Decimal string rendering and bridge validation are tested. |
| Aliased lengths, short reads, extra bytes | Canonical compact lengths, bounds witness, checked arrays and end-of-input guard. | Full equivalence to a specific validator implementation remains unproved. |
| Allocation exhaustion or deep JSON | Cap frames, depth, counts and packet size. Check lower bounds before array traversal. Limit subprocess lifetime. | Repeated requests may consume resources. The UI can require many pages. Permit immediate rejection. |
| Similar addresses and clipped values | Show the entire key in order. Paginate raw and decimal values. Freeze review if the device does not fit. | A terminal/font can still misrepresent glyphs. A physical design needs a trusted font and display driver. |
| Wrong signer, network or blockhash | Check selected key membership. Show payer, all signer flags, full blockhash and untrusted network label. Signature bytes remain unverified. | No device key selection, signature verification, anti-replay chain checks, expiry proof or simulation of success. |
| Compromised FPGA or malicious cartridge | There is no physical interface or signing key in the simulator. | Gate DMA, memory, buses, reset lines, debugging, interrupts and power at a hardware boundary. Deny direct signer access. |
| Display or button spoofing | Explicit confirmation and a permanent DEMO rail. | The trusted controller must own the screen and buttons exclusively during review. Never route approval through game logic. |
| Firmware replacement or downgrade | Pinned dependencies, source audit and reproducible test commands support review. | Require authenticated boot and updates, rollback protection, artifact provenance, protected debug policy and a recovery procedure. |

## Fail-closed rule

Parsing errors end the review. Semantically incomplete but structurally valid requests may be inspected, with a permanent block. Warnings about zero value, repeated source/destination, unsupported execution predictions or unknown fees are informational when the effects themselves are supported. No bypass switch exists. Any future policy change must increment the policy version, update the review copy, and invalidate outstanding sessions.

## Production boundary

A key store alone cannot determine human intent. A physical implementation must authenticate the review controller to the signing component, bind the selected public key and message to a fresh session, and keep display ownership through confirmation. Reset or loss of trust must cancel pending work. The device should reject all transactions relying on unauthenticated context. See the [lookup lifecycle](solana-wire-format.md) and [deployment tradeoffs](hardware-integration.md).
