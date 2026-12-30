# ProofBoy

**Offline Solana transaction review on a simulated handheld.** Lean reads raw legacy and v0 bytes, resolves accounts, interprets a small instruction allowlist and decides eligibility. A Rust terminal device shows every instruction and records a mock event only after a separate confirmation.

**Demo only.** There are no private keys, valid signatures or network submissions in the application. It does not verify supplied signatures, on-chain state, balances, fees, program code or execution outcomes. See the [milestone report](docs/engineering-report.md) and [verification matrix](docs/verification.md).

## Try the device

If you have the Windows x64 demo folder, keep it intact and open **proofboy-simulator.exe** in a Unicode terminal of at least 44 columns by 23 rows. The adjacent **proofboy.exe** is the Lean interpreter. The unsigned bundle needs a trusted local installation and the Microsoft VC++ runtime. No compiler or network connection is needed to review.

Start with **Enter**, select Wallet review with **Z**, and press **Z** on `legacy-sol-transfer`. Advance with Z or the right arrow, return with the left arrow and reject with X. At the end of an eligible review press **Enter**, then **Z**. Press Z again to inspect the exact original message. Escape cancels. See the [complete control guide](docs/simulator.md).

| Example | What to check |
|---|---|
| [Legacy payment](docs/demos/legacy-sol-transfer.txt) | 1.25 SOL, raw lamports, full recipient, 150 message bytes |
| [Two lookup tables](docs/demos/v0-multiple-lookups.txt) | Two distinct payments, table provenance, 207 message bytes including the version byte |
| [Hidden instruction](docs/demos/malicious-hidden-instruction.txt) | Blocked from page one. The second instruction targets an unknown program. |

## Build from source

Use [elan](https://github.com/leanprover/elan) for Lean 4.19.0 and Lake, [rustup](https://rustup.rs/) for Rust 1.88.0 with Clippy and rustfmt, and Python 3.10 or newer for the audit script. On Windows install Visual Studio C++ Build Tools and a Windows SDK for the MSVC target. GNU Make is optional. The first build needs access to the toolchain and package repositories or a populated cache. The Lean package has no third-party library dependencies.

GNU Make provides these commands from the repository root.

```sh
make build
make verify
make fixtures
make differential
make randomized
make lint
make test
make demo
```

`make test` runs the axiom audit and all Rust tests, including the deterministic SDK differential and randomized suites. The other targets are convenient for narrower checks. Fixture regeneration writes the synthetic request corpus. The fixed proptest seed is `0x50524f4f46424f59`.

### Windows PowerShell

```powershell
.\scripts\build.ps1
.\scripts\test.ps1
cargo run --locked -p proofboy-simulator -- --fixture legacy-sol-transfer
```

### Direct commands

Run the following from the repository root. Use `python3` where that is the installed command for Python 3.

```sh
cd lean
lake build
cd ..
cargo build --workspace --locked
python scripts/verify.py
cargo test --workspace --locked
cargo run --locked -p proofboy-fixtures
cargo test --locked -p proofboy-reference --test differential
cargo test --locked -p proofboy-reference --test randomized
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo run --locked -p proofboy-simulator
```

Choose a request directly, or add `--dump` to print every mandatory page with no interaction. The result of a dump is a transcript. It never records an approval.

```sh
cargo run --locked -p proofboy-simulator -- --fixture legacy-sol-transfer
cargo run --locked -p proofboy-simulator -- --fixture v0-multiple-lookups
cargo run --locked -p proofboy-simulator -- --fixture malicious-hidden-instruction
cargo run --locked -p proofboy-simulator -- --file fixtures/valid/legacy-sol-transfer.json --dump
```

To inspect one Lean response from PowerShell, pipe a complete request and close stdin.

```powershell
cd lean
Get-Content -Raw ../fixtures/valid/legacy-sol-transfer.json | lake exe proofboy
cd ..
```

Optional schema checks use `jsonschema==4.23.0` and `python scripts/schemas.py`. For an unsigned x64 demo bundle after a debug build, run `python scripts/bundle_windows.py ../ProofBoy-Windows` with a **new** output directory.

## Repository map

| Location | Responsibility |
|---|---|
| [lean/ProofBoy/Core](lean/ProofBoy/Core) and [Solana](lean/ProofBoy/Solana) | Immutable reads, integer and length decoding, packet framing, permission checks and lookup resolution |
| [Programs](lean/ProofBoy/Programs) and [Review](lean/ProofBoy/Review) | System transfer, both classic SPL transfers, two compute settings, exact formatting and approval rules |
| [Verification](lean/ProofBoy/Verification) and [Tests](lean/ProofBoy/Tests) | Kernel-checked claims and executable checks |
| [Bridge](lean/ProofBoy/Bridge), [schemas](schemas), [proofboy-bridge](crates/proofboy-bridge) | One bounded JSON v1 request per process, validation and fail-closed transport |
| [proofboy-simulator](crates/proofboy-simulator) | Ratatui display, session state machine and mock signing backend |
| [proofboy-reference](crates/proofboy-reference), [proofboy-fixtures](crates/proofboy-fixtures), [fixtures](fixtures/README.md) | Independent SDK oracle, reproducible corpus and negative examples |
| [scripts](scripts), [CI](.github/workflows/ci.yml) | Build, test, proof dependency checks, schema checks and Windows packaging |

Read the [architecture](docs/architecture.md), [wire profile](docs/solana-wire-format.md), [supported programs](docs/supported-programs.md), [threat model](docs/threat-model.md), [hardware investigation](docs/hardware-integration.md) and [roadmap](docs/roadmap.md). The [progress checklist](PROGRESS.md) tracks this milestone.
