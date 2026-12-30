# ProofBoy · Milestone 1 engineering report

The desktop simulator accepts a JSON request carrying the raw bytes of a **legacy or v0 transaction or message**. Lean validates the packet, resolves accounts, identifies each program, builds ordered effects, formats integer amounts and decides eligibility. Rust checks the subprocess exchange, presents the review and records one mock approval or rejection. It never uses a signing key or sends a transaction. The FPGA game mode is a menu entry for future hardware.

## Run

From the project root, `make build`, `make test` and `make demo` build, verify and launch the device. In Windows PowerShell, use `.\scripts\build.ps1`, `.\scripts\test.ps1` and `cargo run --locked -p proofboy-simulator`. The [README](../README.md) gives direct alternatives and a repository map. The provided Windows folder also runs independently of the source checkout.

## Results

| Check | Observed result |
|---|---|
| Windows x64 clean checkout | Built using pinned Lean 4.19.0, Lake 5.0.0 and Rust 1.88.0 with cached dependencies, fresh Lean and Rust build directories and Cargo offline. Regeneration left the fixture tree unchanged. |
| Formal checks | 58 named theorems compiled. Every dependency report contained only standard Lean axioms or none. |
| Executable Lean checks | 103 passed, comprising 81 wire and 22 review checks. |
| Rust tests | 34 passed, zero failed or ignored. Five bridge, ten simulator, ten differential, three direct protocol and six property tests. |
| Randomized inputs | 144 generated cases across six fixed-seed properties, including truncation, mutations, random payments, instruction order and mixed lookup groups. These cases are included in the six property tests. |
| SDK corpus | 70 deterministic requests. 23 valid, 28 malformed or outside the strict profile, 19 adversarial. Of these, 28 eligible reviews were compared field by field, 16 blocked reviews were inspected, 23 had specific Lean parse errors and three failed Rust transport checks. |
| Schemas and lint | All 70 request/response pairs had the expected schema outcomes. Rustfmt and Clippy with warnings denied passed. |
| Device | Interactive terminal flows and noninteractive output checked. The three [transcripts](demos) matched the source and portable builds. |

The Windows runs used the installed stable Rust compiler at the pinned 1.88.0 version and a workspace-local Lean distribution. GNU Make, direct Cargo and Lake commands and both PowerShell scripts ran locally. The Git Bash runtime could not start under this Windows sandbox. The POSIX wrapper scripts and the hosted Linux workflow remain untested here.

## Three live reviews

| Fixture | Observation | Final outcome |
|---|---|---|
| [legacy-sol-transfer](demos/legacy-sol-transfer.txt) | Page 4 showed 1.25 SOL, exactly 1,250,000,000 lamports. Page 5 showed all of `8qbHbw2BbbTHBW1sbeqakYXVKRQM8Ne7pLK7m6CVfeR`. | After 17 pages, Enter and Z produced a mock event for the 150 original message bytes, excluding the 65-byte envelope. |
| [v0-multiple-lookups](demos/v0-multiple-lookups.txt) | Two recipients, 1.25 SOL and 7 lamports, appeared separately. The two local pins supplied entries 1 and 2 in different tables. | After 27 pages, the event held 207 message bytes beginning with `80` hex. |
| [malicious-hidden-instruction](demos/malicious-hidden-instruction.txt) | The apparent payment was followed by a foreign program. Page 10 identified the second action and the blocked status remained visible across all 24 pages. | Enter and Z could not approve. X produced rejection. |

## Coverage and decisions

The [strict profile](supported-programs.md) permits System Transfer, single-authority classic SPL Transfer and TransferChecked, SetComputeUnitLimit and SetComputeUnitPrice. The unchecked form displays raw units. A checked transfer takes precision from its instruction. Zero values and self-transfers are highlighted. Token-2022, multisig token forms, unknown variants, missing or untrusted addresses and duplicate resolved keys block approval. Only locally compiled demonstration tables are eligible. No network or token symbol is authenticated.

The [verification matrix](verification.md) lists all theorems and their assumptions. Key results include `readBytes_returns_original_slice`, `decode_encode_u64`, `shortVec_decode_encode`, `shortVec_canonical`, `parse_success_consumes_all_bytes`, `parsed_message_matches_original_slice`, `lookup_resolution_order_correct`, `system_transfer_sound`, `system_transfer_complete`, `reviewed_sol_payment`, `token_transfer_checked_sound`, `unknown_program_blocks_approval`, `supplied_lookup_blocks_approval` and `approval_nonvacuous`.

The proof boundary ends in Lean. Base58 and decimal rendering round trips, complete byte-level SDK equivalence, JSON serialization, Rust navigation and physical display integrity remain outside the proved claims. The [threat model](threat-model.md) assumes trusted desktop binaries, OS and display. None of the tests authenticate signatures, account state or future runtime behavior.

The next step is an [isolated review processor prototype](hardware-integration.md) with exclusive display and button control, allocator and stack instrumentation and mock-only fault tests. Resolve the trusted signer and lookup-state design before introducing any production signing component.
