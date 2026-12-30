# Handheld simulator

Use a Unicode terminal with at least 44 columns and 23 rows. The LCD uses 32 columns and eight body rows. Shrinking the window pauses progression until the entire device fits again. X and Escape remain available. The top rail always says **DEMO**. No keypair, network connection or Solana RPC endpoint is used.

## Start a review

Build Lean first with `lake build` in `lean/`. From the repository root, launch the home screen flow with `cargo run -p proofboy-simulator`. Press Enter at boot, choose Wallet review and press Z. Game slot explains that gaming hardware is deferred.

These commands open specific requests directly.

```sh
cargo run -p proofboy-simulator -- --fixture legacy-sol-transfer
cargo run -p proofboy-simulator -- --fixture v0-multiple-lookups
cargo run -p proofboy-simulator -- --fixture malicious-hidden-instruction
cargo run -p proofboy-simulator -- --file fixtures/valid/legacy-sol-transfer.json --dump
```

`--file` accepts a single [request JSON object](../schemas/review-request.schema.json). Use `--dump` with any example to print mandatory pages without confirming. Its exit status reports whether a review was produced. A blocked transaction can have a complete review. A transport or parsing error prints an error and exits with failure. See the [fixture catalog](../fixtures/README.md) for expected outcomes.

## Buttons

| Key | Behavior |
|---|---|
| Up or left | Previous fixture or previous page. Disarms confirmation. |
| Down or right | Next fixture or next page. Stops at the last review page. |
| Z / A | Open or advance. Confirms only on the separately armed screen. |
| X / B | Reject any active review, including an armed one. Leaves a result screen. |
| Enter / Start | Start or select. During review, arms only from the final eligible page. |
| Tab / Select | Switch modes, jump to the next fixture category or step back during review. |
| Escape | Cancel a review and return home, go back from mode selection or exit. |

Read each instruction, requested permissions and fee caveats. Compare **every character** of each key in line order. A public key appears in groups of up to 11 characters. The address on a token destination screen names a token account. Its owner is unknown. Transfer amounts describe requests. Actual execution, balances and total fees remain uncertain.

A blocked review shows **BLOCKED** throughout, including when a supported transfer precedes an unknown program. Check raw instruction bytes and account references in order. Neither advancing nor pressing Enter and Z can approve it.

On an eligible final page, press **Enter**, then **Z**. The result records a simulated event. Press Z again to inspect the exact message in hex. It excludes any signature envelope and retains the v0 prefix. Press X to return home. Starting another review always begins at the first page.

## Binding and trust

Each review uses a fresh child process, pipes and process-local request ID. The bridge bounds input to 64 KiB and output to 1 MiB. It rejects unexpected fields, unsupported schemas, stale IDs, mismatched original message bytes and inconsistent accounts, instruction roles and displayed numbers. A missing or failed child, timeout after 10 seconds, malformed frame or blocking condition cannot create an approval. Rust reads the Lean review and never derives effects from transaction data.

An immutable request snapshot binds input type and bytes, selected public key, cluster and supplied lookup data. The simulator compares the full parsed request again at each step, including confirmation. A changed or unreadable request closes the review. Changes between input events cannot change the stored bytes. The single-use approval also carries the local request ID, resolved accounts with provenance and policy version. The mock backend retains only the latest event in memory. A future signer would authorize only the original message bytes after verifying the context. No JSON, display string, host digest or signature envelope belongs in the signing input.

The desktop process, Lean executable, files in the trusted installation, OS, display and keyboard are assumed trustworthy. A session ID identifies one exchange and provides no cryptographic authentication. The host-selected signer and network are demo labels. A real signer needs an independently selected key and exclusive control of display and approval buttons. Tests cover progression and rendering. They cannot establish that a human read each screen.

A source build uses the Lean binary in `lean/.lake/build/bin/` and the checkout's `fixtures/`. For the portable layout a marker named `proofboy-demo.txt` beside the simulator selects the adjacent Lean executable and fixtures directory. Keep the trusted bundle together. The bridge never searches the current working directory or PATH for an alternative interpreter after failure.

## Tests

After building Lean, run `cargo test -p proofboy-bridge -p proofboy-simulator`. The suite uses real Lean subprocesses alongside simulated transport failures and forged response tests. Ratatui's in-memory terminal checks the actual rendered LCD against golden SOL and recipient pages. Session tests cover blocked multi-instruction requests, rejections, stale context, replacement before confirmation and exact v0 message capture.
