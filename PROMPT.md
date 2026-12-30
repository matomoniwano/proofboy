# Project: A Lean 4–Verified Solana Hardware Wallet and Transaction Parser

You are a senior systems engineer, Lean 4 formal verification specialist, embedded systems engineer, and Solana protocol developer.

Your task is to design and begin implementing a production-quality software foundation for a dual-mode handheld gaming device that also functions as a Solana hardware wallet.

You have permission to create and modify files in the current repository, install necessary project dependencies, run builds, execute tests, and iterate on your implementation until the first milestone is complete.

**Start implementing the software immediately. Do not stop after producing an architecture document or implementation plan.**

## 1. Project vision

The physical device is inspired by the ModRetro Chromatic, a modern FPGA-based handheld gaming console compatible with classic Game Boy cartridges.

The device will eventually support two operating modes.

### Gaming mode

- FPGA-based retro gaming.
- Physical directional pad, A/B buttons, Start and Select.
- Small, low-resolution color display.
- Conventional handheld gaming experience.

### Hardware wallet mode

- Communicates with a desktop, browser, or mobile Solana wallet.
- Receives serialized Solana transactions.
- Independently parses the transaction on the device.
- Displays exactly what the user is being asked to authorize.
- Allows physical approval or rejection.
- Signs approved transactions using isolated private-key storage.

The defining feature of this project is that the **Solana transaction parser, instruction decoder, transaction interpretation logic, and critical approval-policy logic will be implemented and formally verified in Lean 4 wherever practical.**

The primary objective is to eliminate blind signing for supported transactions and prevent a compromised host computer from misleading the user about what they are authorizing.

For the first milestone, build a fully functional desktop simulator with a Lean 4 parsing and verification core. Physical hardware integration will come later.

Use `ProofBoy` as the provisional internal project name.

---

## 2. Core engineering principles

Follow these principles throughout the implementation.

1. Lean 4 is the authoritative implementation of transaction interpretation.
2. Treat all incoming transaction bytes and externally supplied metadata as untrusted.
3. Every displayed transaction effect must be traceable to specific transaction bytes and, where necessary, explicitly identified external account data.
4. Preserve the exact original message bytes that would be signed.
5. Never silently ignore an instruction, unsupported program, unresolved address, or parsing failure.
6. Fail closed whenever the transaction cannot be interpreted sufficiently for the configured approval policy.
7. Keep parsing, validation, address resolution, semantic interpretation, formatting, and approval policy as separate modules.
8. Use exact integer arithmetic for all monetary values.
9. Make the core deterministic, pure, bounded, and suitable for eventual embedded deployment.
10. Clearly distinguish formally proved properties, properties covered by tests, and assumptions that remain outside the verification boundary.

Do not claim that arbitrary Solana program execution can be completely predicted from transaction bytes alone.

Solana programs can depend on account state, cross-program invocations, runtime conditions, upgradeable code, and other external information. The device must accurately communicate these limitations.

---

## 3. Preferred technology stack

### Primary implementation — Lean 4

Use Lean 4 for the following components.

- Binary transaction parsing.
- Compact-u16 decoding.
- Static account extraction.
- Versioned message parsing.
- Address lookup table resolution.
- Instruction decoding.
- Transaction semantic representation.
- Human-readable transaction formatting.
- Approval eligibility decisions.
- Formal specifications and proofs.

Use:

- Lean 4.
- Lake.
- Lean's standard library.
- Mathlib only where it provides substantial value.

Pin a compatible Lean toolchain in `lean-toolchain`.

Prefer standard library implementations for the executable core to minimize future embedded runtime and dependency requirements.

Avoid the following in security-critical Lean code.

- `sorry`
- `admit`
- Custom axioms
- `unsafe`
- `partial`
- Unchecked array indexing
- Panic-based error handling
- Unbounded recursion
- Unnecessary external functions

Use explicit total functions, structural recursion, well-founded recursion, proof-carrying types, and `Except`-based error handling.

### Supporting implementation — Rust

Use stable Rust for:

- Desktop simulator.
- Transport layer.
- Lean subprocess integration.
- JSON serialization and validation.
- Display rendering.
- Simulator state management.
- Independent reference testing against the Solana SDK.
- Future embedded integration interfaces.

Preferred libraries, where appropriate, include:

- `serde`
- `serde_json`
- `thiserror`
- `anyhow` for application-level errors
- `bs58`
- `base64`
- `hex`
- `ratatui`
- `crossterm`
- `proptest`
- Official Solana and SPL Rust SDK crates

Use compatible pinned dependencies and commit `Cargo.lock`.

Keep the Solana SDK dependency primarily in the reference testing and fixture-generation components. The simulator must use the Lean implementation for transaction interpretation.

### Optional future components

Design the architecture to accommodate:

- Rust `no_std` environments.
- ESP32-S3 or comparable microcontrollers.
- Dedicated secure elements.
- Lean-generated C integration.
- USB communication.
- WebUSB.
- TypeScript browser simulators.
- Solana wallet adapters.
- FPGA-based gaming mode.

Do not attempt to implement all of these during the first milestone.

---

## 4. Required system architecture

Implement the following processing pipeline.

```text
Untrusted serialized transaction
              │
              ▼
     Transport validation
              │
              ▼
      Lean binary parser
              │
              ▼
    Structural validation
              │
              ▼
    Address table resolver
              │
              ▼
   Instruction identification
              │
              ▼
    Semantic interpretation
              │
              ▼
     Verified review model
              │
              ▼
    Approval policy engine
              │
              ▼
      Rust device simulator
              │
         ┌────┴────┐
         ▼         ▼
      Approve    Reject
         │
         ▼
   Simulated signing event
```

The Rust simulator must consume structured review information produced by Lean.

Do not implement a second, independent transaction interpretation engine in the simulator.

The independent Rust reference decoder exists for testing and interoperability checks only.

---

## 5. Suggested repository structure

Create a clean monorepo using approximately the following structure.

```text
proofboy/
├── README.md
├── AGENTS.md
├── LICENSE
├── .gitignore
├── Makefile
├── Cargo.toml
├── Cargo.lock
│
├── lean/
│   ├── lean-toolchain
│   ├── lakefile.toml
│   ├── lake-manifest.json
│   ├── ProofBoy.lean
│   ├── Main.lean
│   │
│   └── ProofBoy/
│       ├── Core/
│       │   ├── Bytes.lean
│       │   ├── Cursor.lean
│       │   ├── Errors.lean
│       │   ├── ShortVec.lean
│       │   ├── Integer.lean
│       │   └── Base58.lean
│       │
│       ├── Solana/
│       │   ├── Types.lean
│       │   ├── Constants.lean
│       │   ├── Header.lean
│       │   ├── Accounts.lean
│       │   ├── Instruction.lean
│       │   ├── Legacy.lean
│       │   ├── Versioned.lean
│       │   ├── AddressLookupTable.lean
│       │   ├── Transaction.lean
│       │   └── Validation.lean
│       │
│       ├── Programs/
│       │   ├── Registry.lean
│       │   ├── SystemProgram.lean
│       │   ├── SPLToken.lean
│       │   ├── Token2022.lean
│       │   ├── ComputeBudget.lean
│       │   └── Unknown.lean
│       │
│       ├── Review/
│       │   ├── Types.lean
│       │   ├── Interpreter.lean
│       │   ├── Amount.lean
│       │   ├── Formatter.lean
│       │   ├── Warnings.lean
│       │   └── Policy.lean
│       │
│       ├── Verification/
│       │   ├── Bytes.lean
│       │   ├── ShortVec.lean
│       │   ├── Parser.lean
│       │   ├── Accounts.lean
│       │   ├── SystemTransfer.lean
│       │   ├── TokenTransfer.lean
│       │   ├── Formatter.lean
│       │   └── Policy.lean
│       │
│       ├── Bridge/
│       │   ├── Request.lean
│       │   ├── Response.lean
│       │   └── Json.lean
│       │
│       └── Tests/
│           ├── Unit.lean
│           ├── Fixtures.lean
│           └── Negative.lean
│
├── crates/
│   ├── proofboy-bridge/
│   ├── proofboy-simulator/
│   ├── proofboy-reference/
│   └── proofboy-fixtures/
│
├── fixtures/
│   ├── valid/
│   ├── invalid/
│   ├── adversarial/
│   ├── lookup-tables/
│   └── expected/
│
├── schemas/
│   ├── review-request.schema.json
│   └── review-response.schema.json
│
├── docs/
│   ├── architecture.md
│   ├── solana-wire-format.md
│   ├── threat-model.md
│   ├── verification.md
│   ├── supported-programs.md
│   ├── hardware-integration.md
│   └── roadmap.md
│
├── scripts/
│   ├── build.sh
│   ├── build.ps1
│   ├── test.sh
│   └── test.ps1
│
└── .github/
    └── workflows/
        └── ci.yml
```

Adapt this structure if necessary to match actual Lean module conventions and Rust workspace requirements.

Avoid creating large numbers of empty placeholder files. Every module created during the first milestone should contain meaningful implementation or documentation.

---

## 6. Solana transaction wire format

Implement the actual binary wire format used by Solana.

Do not parse RPC-provided transaction descriptions or rely on `jsonParsed` responses.

Support separate entry points for:

- Fully serialized transactions.
- Serialized messages without a signature envelope.

The caller must explicitly specify the input type. Do not guess between transaction and message representations.

### 6.1 Legacy and v0 transaction envelope

```text
compact-u16 signature_count
signature_count × 64-byte Ed25519 signatures
serialized_message
```

For the legacy and v0 formats, enforce the 1,232-byte serialized transaction limit.

For message-only input, account for the implied signature envelope when enforcing the supported transaction size profile.

Preserve:

- Original input bytes.
- Original serialized message bytes.
- Signature positions.
- Message starting offset.
- Parsed transaction version.
- Exact bytes consumed.

Accept correctly sized zero-filled signature slots for unsigned and partially signed simulator fixtures.

Never represent placeholder signatures as verified signatures.

### 6.2 Message version detection

For a serialized message:

- A first byte with the high bit unset indicates a legacy message.
- `0x80` indicates a version 0 message.
- Other version prefixes must produce an explicit unsupported-version result.

Restrict the first milestone to legacy and v0.

Reject unsupported full-transaction formats, including the distinct v1 envelope beginning with `0x81`. Do not accidentally interpret a future transaction envelope as a supported legacy transaction. [solana.com](https://solana.com/developers/docs/core/transactions/versioned-transactions?utm_source=chatgpt.com)

### 6.3 Message header

Parse the following three unsigned bytes.

```text
num_required_signatures
num_readonly_signed_accounts
num_readonly_unsigned_accounts
```

The legacy message begins directly with this header.

A v0 message begins with `0x80`, followed by this header.

Validate all relationships between header fields and the static account list.

At minimum, require:

```text
num_required_signatures > 0

num_readonly_signed_accounts
    < num_required_signatures

num_required_signatures
    + num_readonly_unsigned_accounts
    <= static_account_count
```

For complete transaction envelopes, require the signature count to match the number of required signatures.

Account index zero must identify the writable signer serving as the fee payer.

### 6.4 Static account keys

Parse:

```text
compact-u16 account_count
account_count × 32-byte public keys
```

Derive account permissions from the header and account ordering.

| Account group | Signer | Writable |
|---|---|---|
| First group | Yes | Yes |
| Second group | Yes | No |
| Third group | No | Yes |
| Fourth group | No | No |

Distinguish requested message permissions from any additional runtime restrictions.

Do not assume that the fee payer is always the transfer source or token authority.

### 6.5 Recent blockhash

Parse exactly 32 bytes.

Preserve the blockhash and expose its full Base58 representation in the transaction details view.

Do not claim that a blockhash is fresh or valid without trusted external information.

### 6.6 Compiled instructions

Parse:

```text
compact-u16 instruction_count

for each instruction:
    u8 program_id_index
    compact-u16 account_index_count
    account_index_count × u8 account_indices
    compact-u16 instruction_data_length
    instruction_data_length × u8 instruction_data
```

Preserve:

- Original instruction order.
- Original account index order.
- Repeated account indices.
- Exact instruction data.
- Instruction starting and ending byte offsets.

Reject invalid program and account indices.

For legacy and v0 messages, program IDs must refer to static account keys and must not refer to account index zero.

### 6.7 Compact-u16 encoding

Implement Solana's canonical short-vector length encoding directly in Lean.

Requirements:

- Unsigned 16-bit range.
- Base-128 little-endian groups.
- One to three bytes.
- Continuation bit in the high bit.
- Only the lowest two bits of a terminal third byte may contain value data.
- Reject overflow.
- Reject truncated sequences.
- Reject noncanonical aliases.
- Reject continuation beyond the third byte.

Include at least these test vectors.

| Hex bytes | Expected result |
|---|---:|
| `00` | 0 |
| `01` | 1 |
| `7f` | 127 |
| `80 01` | 128 |
| `ff 01` | 255 |
| `80 02` | 256 |
| `ff 7f` | 16383 |
| `80 80 01` | 16384 |
| `ff ff 03` | 65535 |
| `80 00` | Reject |
| `81 00` | Reject |
| `80` | Reject |
| `ff ff 04` | Reject |
| `80 80 80` | Reject |

Use the official Solana short-vector implementation as the interoperability reference. [source](https://docs.rs/solana-short-vec/latest/src/solana_short_vec/lib.rs.html?utm_source=chatgpt.com)

### 6.8 Version 0 address lookup tables

After the compiled instructions, parse:

```text
compact-u16 lookup_count

for each lookup:
    32-byte lookup_table_account_key

    compact-u16 writable_index_count
    writable_index_count × u8 writable_indices

    compact-u16 readonly_index_count
    readonly_index_count × u8 readonly_indices
```

Implement address resolution as a separate pure function.

The final account list must be assembled in exactly this order:

```text
static_account_keys
++
all_loaded_writable_addresses
++
all_loaded_readonly_addresses
```

Preserve lookup-table order and index order within each category.

Do not interleave writable and readonly addresses table by table.

For example:

```text
Static keys:       [A, B, C]

Table One:
    Writable:      [D, E]
    Readonly:      [F]

Table Two:
    Writable:      [G]
    Readonly:      [H, I]

Resolved keys:     [A, B, C, D, E, G, F, H, I]
```

Important constraints:

- Loaded addresses cannot be transaction signers.
- Program IDs must remain static.
- A v0 message may have no lookup entries.
- Each individual lookup entry must reference at least one address.
- Validate every lookup index.
- Reject combined account counts exceeding the 256-entry index space.
- Distinguish the index-space limit from network-specific account-lock limits.
- Detect duplicate resolved account keys and report them separately from repeated instruction references.

The official v0 implementation defines the relevant sanitization and address-ordering requirements. [source](https://docs.rs/solana-message/latest/src/solana_message/versions/v0/mod.rs.html?utm_source=chatgpt.com)

### 6.9 Trust model for lookup tables

A serialized v0 transaction contains table addresses and indices. It does not contain all the resolved public keys.

This creates an important security boundary.

A malicious computer could supply incorrect lookup-table contents and cause the device to display a different recipient.

Implement an explicit provenance model similar to:

```lean
inductive LookupTrust
  | unresolved
  | untrusted
  | pinnedDemo
  | authenticated
```

For the first milestone:

- Support deterministic, locally pinned lookup-table fixtures.
- Allow externally provided lookup data for inspection.
- Block approval when external lookup data is untrusted.
- Never accept an arbitrary host-provided `trusted: true` flag as proof of authenticity.
- Clearly display unresolved or untrusted addresses.
- Account for relevant lookup-table activation, extension, and deactivation constraints in the design documentation.

Document how a future hardware implementation could authenticate lookup-table contents independently.

---

## 7. Lean 4 data model

Design strongly typed representations of the Solana transaction structure.

The following is illustrative. Adapt it into idiomatic, compiling Lean 4.

```lean
structure Pubkey where
  bytes : ByteArray
  size_eq : bytes.size = 32

structure Signature where
  bytes : ByteArray
  size_eq : bytes.size = 64

structure Blockhash where
  bytes : ByteArray
  size_eq : bytes.size = 32

structure MessageHeader where
  requiredSignatures : UInt8
  readonlySigned : UInt8
  readonlyUnsigned : UInt8

structure CompiledInstruction where
  programIdIndex : UInt8
  accountIndices : Array UInt8
  data : ByteArray

structure AddressTableLookup where
  accountKey : Pubkey
  writableIndices : Array UInt8
  readonlyIndices : Array UInt8

inductive MessageVersion
  | legacy
  | v0

structure SolanaMessage where
  version : MessageVersion
  header : MessageHeader
  staticAccounts : Array Pubkey
  recentBlockhash : Blockhash
  instructions : Array CompiledInstruction
  lookups : Array AddressTableLookup

structure SolanaTransaction where
  signatures : Array Signature
  message : SolanaMessage
  rawMessage : ByteArray
```

Define separate types representing:

- Parsed messages.
- Structurally validated messages.
- Resolved account lists.
- Resolved instructions.
- Decoded instructions.
- Transaction review models.
- Approval decisions.

Where practical, use Lean's type system to prevent an unvalidated or unresolved transaction from being accidentally treated as eligible for approval.

---

## 8. Binary parser implementation

Implement a small, reusable, total binary parsing framework in Lean.

Use an immutable cursor similar to:

```lean
structure Cursor where
  input : ByteArray
  offset : Nat
  valid : offset ≤ input.size
```

Provide composable parsing operations equivalent to:

```lean
readU8
readU16LE
readU32LE
readU64LE
readBytes
readPubkey
readSignature
readBlockhash
readShortVec
readArray
remaining
expectEnd
```

Prefer an interface similar to:

```lean
abbrev Parser (α : Type) :=
  Cursor → Except ParseError (α × Cursor)
```

Every successful operation must preserve the cursor's validity invariant.

Create structured parsing errors, including:

```lean
inductive ParseError
  | unexpectedEnd
  | invalidLength
  | nonCanonicalShortVec
  | integerOverflow
  | unsupportedVersion
  | invalidHeader
  | invalidSignatureCount
  | invalidProgramIndex
  | invalidAccountIndex
  | invalidLookupIndex
  | transactionTooLarge
  | trailingBytes
  | resourceLimitExceeded
```

Extend errors with relevant offsets, field names, and expected versus actual lengths.

Resource safety requirements:

- Validate lengths before allocating.
- Use checked arithmetic.
- Reject impossible counts immediately.
- Never allocate memory proportional to an unvalidated attacker-controlled length.
- Require complete consumption of the input.
- Reject unexpected trailing bytes.
- Ensure termination for every possible input.

---

## 9. Instruction decoding and semantic interpretation

Implement a program registry keyed by the exact 32-byte program ID.

Never identify an instruction solely by its discriminator or data layout.

### 9.1 System Program

Program ID:

```text
11111111111111111111111111111111
```

Implement strict decoding of `SystemInstruction::Transfer`.

Wire format:

```text
u32 little-endian discriminator = 2
u64 little-endian lamports
```

Expected data length:

```text
12 bytes
```

Account positions:

| Position | Meaning | Required permission |
|---|---|---|
| 0 | Source | Writable signer |
| 1 | Destination | Writable |

Use exact instruction lengths and account arity for the supported review profile.

A transaction requesting 0.01 SOL has the following instruction data:

```text
02 00 00 00 80 96 98 00 00 00 00 00
```

Expected amount:

```text
10,000,000 lamports
0.01 SOL
```

Verify the layout against the official System Program instruction documentation. [solana.com](https://solana.com/developers/docs/core/instructions/instruction-structure?utm_source=chatgpt.com)

Recognize or explicitly classify other System Program instructions, including:

- CreateAccount
- Assign
- Allocate
- TransferWithSeed
- AdvanceNonceAccount
- WithdrawNonceAccount
- AuthorizeNonceAccount

Only allow approval for instruction variants that have a complete supported semantic interpretation.

### 9.2 Classic SPL Token Program

Program ID:

```text
TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA
```

Implement strict decoding for these two instructions.

#### Transfer

```text
u8 discriminator = 3
u64 little-endian amount
```

Expected data length is nine bytes.

Account positions:

```text
0 = Source token account
1 = Destination token account
2 = Authority
3+ = Optional multisignature signers
```

An unchecked token transfer does not include the mint address or token decimals.

Display the raw token amount when those details cannot be independently established.

Do not guess token identity, symbol, mint, or precision.

#### TransferChecked

```text
u8 discriminator = 12
u64 little-endian amount
u8 decimals
```

Expected data length is ten bytes.

Account positions:

```text
0 = Source token account
1 = Mint
2 = Destination token account
3 = Authority
4+ = Optional multisignature signers
```

For the first milestone, implement the single-authority case.

Detect multisignature variants and mark them unsupported for approval until their complete validation is implemented.

Validate source and destination writability and the applicable signing authority.

Clearly distinguish:

- Source token account.
- Destination token account.
- Mint address.
- Signing authority.
- Token account owner, when independently known.

Never label a token account address as its owner's wallet address without authenticated account information.

For `TransferChecked`, show the exact raw amount, the supplied decimals, and the corresponding decimal representation. Explain through the review model that the decimals are instruction-supplied and checked during execution.

Confirm the layouts and account ordering against the official SPL Token interface. [source](https://docs.rs/spl-token-interface/latest/src/spl_token_interface/instruction.rs.html?utm_source=chatgpt.com)

### 9.3 Token-2022

Program ID:

```text
TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb
```

Treat Token-2022 as a separate program family.

Token-2022 extensions may introduce:

- Transfer fees.
- Transfer hooks.
- Permanent delegates.
- Additional authority behavior.
- Additional account requirements.
- Confidential transfers.
- Scaled user-interface amounts.

Implement program identification and safe basic instruction classification during the first milestone.

Block simulated approval for Token-2022 instructions until the relevant extension and account-state semantics are supported.

Never assume that the requested transfer amount equals the recipient's net received amount. Transfer fees and hooks can change execution behavior. [source](https://docs.rs/spl-token-2022-interface/latest/src/spl_token_2022_interface/lib.rs.html?utm_source=chatgpt.com)

### 9.4 Compute Budget Program

Recognize the program:

```text
ComputeBudget111111111111111111111111111111
```

Implement support for:

- `SetComputeUnitLimit`
- `SetComputeUnitPrice`

Verify their exact binary layouts against the pinned official SDK.

Show requested compute-unit limits and prices.

Use exact integer arithmetic for fee calculations.

When sufficient information is available, calculate the requested prioritization fee upper bound using the correct rounding semantics.

When necessary information is unavailable, display an explicit unknown value.

Do not present an estimated network fee as a guaranteed exact fee.

### 9.5 Additional instruction families

Create an extensible design allowing future support for:

- Associated Token Account Program.
- SPL Token Approve.
- SPL Token Revoke.
- SetAuthority.
- CloseAccount.
- MintTo.
- Burn.
- Memo Program.
- Stake Program.
- Durable nonce transactions.
- Jupiter swaps.
- Raydium swaps.
- Orca swaps.
- Pump.fun instructions.
- Anchor-based programs.

Do not pretend to support these programs until the associated semantics have been implemented and tested.

### 9.6 Unknown instructions

For every unsupported instruction, preserve and display:

- Instruction number.
- Full program ID.
- Account references.
- Signer and writable flags.
- Data length.
- Raw instruction data in an inspectable hexadecimal view.
- A clear warning.

Example:

```text
UNKNOWN PROGRAM

Instruction 2 of 3

This instruction may
modify writable accounts.

Unable to determine
the requested action.

APPROVAL BLOCKED
```

A transaction containing a legitimate SOL transfer followed by an unknown instruction must never receive an ordinary transfer-only approval screen.

---

## 10. Semantic transaction review model

Create an intermediate representation for instruction meaning and device presentation.

For example:

```lean
inductive TransactionEffect
  | solTransfer
      (source : Pubkey)
      (destination : Pubkey)
      (lamports : UInt64)

  | tokenTransfer
      (source : Pubkey)
      (destination : Pubkey)
      (authority : Pubkey)
      (amount : UInt64)

  | tokenTransferChecked
      (source : Pubkey)
      (mint : Pubkey)
      (destination : Pubkey)
      (authority : Pubkey)
      (amount : UInt64)
      (decimals : UInt8)

  | computeUnitLimit
      (units : UInt32)

  | computeUnitPrice
      (microLamports : UInt64)

  | unsupported
      (program : Pubkey)
      (data : ByteArray)
```

Every effect must retain a reference to its originating instruction.

Design a structured review model containing:

- Transaction version.
- Fee payer.
- Required signer keys.
- Selected device signer.
- Recent blockhash.
- Static accounts.
- Loaded accounts.
- Account permissions.
- Lookup-table provenance.
- Program IDs.
- Ordered instructions.
- Interpreted effects.
- Monetary amounts.
- Warnings.
- Blocking conditions.
- Approval eligibility.
- Original message identifier.

Do not combine multiple transfers into a single total in a way that hides individual recipients.

Allow users to inspect every instruction separately.

Handle self-transfers explicitly. A transfer instruction with identical source and destination must not be misleadingly presented as an ordinary outgoing payment.

---

## 11. Exact monetary formatting

Implement monetary formatting in Lean using integer arithmetic.

Never use `Float`, JavaScript floating-point numbers, or approximate decimal conversions.

For SOL:

```text
1 SOL = 1,000,000,000 lamports
```

Required examples:

| Raw lamports | Display |
|---:|---|
| 0 | 0 SOL |
| 1 | 0.000000001 SOL |
| 1000 | 0.000001 SOL |
| 100000000 | 0.1 SOL |
| 1000000000 | 1 SOL |
| 1250000000 | 1.25 SOL |
| 18446744073709551615 | 18446744073.709551615 SOL |

For token amounts:

| Raw amount | Decimals | Display |
|---:|---:|---|
| 1000000 | 6 | 1 |
| 1234567 | 6 | 1.234567 |
| 1 | 9 | 0.000000001 |
| 500 | 0 | 500 |

Requirements:

- Never silently round.
- Never truncate significant digits.
- Never use scientific notation for approval amounts.
- Support the complete unsigned 64-bit amount range.
- Handle large decimal counts safely.
- Always make the original raw amount inspectable.
- Serialize monetary integers across JSON boundaries as canonical decimal strings.

If an amount cannot fit on one display page, paginate it without removing information.

---

## 12. Formal verification requirements

Formal verification is a central deliverable.

Write actual Lean theorem statements and machine-checked proofs.

Do not satisfy this requirement using test cases alone.

### 12.1 Cursor and binary-reading correctness

Prove properties equivalent to:

```lean
theorem readBytes_preserves_input
theorem readBytes_exact_length
theorem readBytes_advances_exactly
theorem readBytes_within_bounds
theorem readBytes_returns_original_slice
theorem successful_read_never_moves_backwards
```

For every successful read, prove that the returned bytes correspond to the exact requested slice of the original input.

### 12.2 Integer decoding correctness

Define independent mathematical specifications for little-endian integers.

Prove that the executable decoder agrees with these specifications.

Target:

```lean
theorem decodeU32LE_correct
theorem decodeU64LE_correct
```

Where practical, prove round-trip properties.

```lean
theorem decode_encode_u64
    (x : UInt64) :
    decodeU64LE (encodeU64LE x) = .ok x
```

Adapt theorem signatures to the actual parser representation.

### 12.3 Compact-u16 correctness

Implement a canonical short-vector encoder for testing and proof purposes.

Prove:

```lean
theorem shortVec_decode_encode
theorem shortVec_result_in_range
theorem shortVec_consumes_at_most_three_bytes
```

Work toward proving canonical uniqueness and rejection of overlong encodings.

### 12.4 Parser completeness of consumption

Prove that a successful public parse consumes the complete selected input.

```lean
theorem parse_success_consumes_all_bytes
```

Prove that the preserved raw message is exactly the appropriate original byte slice.

```lean
theorem parsed_message_matches_original_slice
```

### 12.5 Account-resolution correctness

Prove properties covering:

- Successful account lookups return the intended account.
- Validated account indices are within bounds.
- Static account positions remain unchanged during lookup-table resolution.
- Loaded addresses are never assigned signer status.
- Writable lookup addresses precede readonly lookup addresses.

Target:

```lean
theorem resolved_static_keys_preserved
theorem loaded_keys_are_non_signers
theorem resolved_account_index_correct
theorem lookup_resolution_order_correct
```

### 12.6 System transfer semantic correctness

This is the most important initial semantic proof.

Define an independent declarative specification for a supported System Program transfer.

The specification must express:

- Exact System Program identity.
- Correct discriminator.
- Exact data layout.
- Correct account references.
- Correct source and destination permissions.
- Correct little-endian monetary amount.

Prove that whenever the implemented decoder produces a SOL transfer, the declarative specification holds.

Target:

```lean
theorem system_transfer_sound
```

Also establish the reverse direction for the supported profile.

```lean
theorem system_transfer_complete
```

The desired security property is that the decoder cannot return a different source, destination, or amount from those encoded in a supported instruction.

Carry the result through review construction.

```lean
theorem displayed_sol_transfer_matches_instruction
```

The theorem should connect the actual review fields to the originating validated instruction.

Avoid proving a property that merely restates the implementation definition.

### 12.7 SPL Token correctness

Apply the same approach to classic SPL token instructions.

Target:

```lean
theorem token_transfer_sound
theorem token_transfer_checked_sound
theorem displayed_token_amount_correct
theorem unchecked_transfer_does_not_invent_mint
```

Prioritize `TransferChecked` after System Program transfers.

### 12.8 Monetary formatting correctness

Prove that splitting an amount into whole and fractional components preserves its exact value.

For SOL, prove the mathematical equivalent of:

```text
whole × 1,000,000,000 + fractional = lamports
```

Prove the applicable remainder bounds.

Extend these results toward an exact decimal string round trip.

### 12.9 Approval policy correctness

Define the approval policy in Lean.

Prove properties equivalent to:

```lean
theorem approval_implies_successful_validation
theorem approval_implies_all_instructions_supported
theorem approval_implies_no_blocking_warnings
theorem approval_implies_addresses_resolved
theorem approval_implies_selected_signer_required
theorem approval_implies_nonempty_review
theorem unknown_instruction_blocks_approval
theorem untrusted_lookup_blocks_approval
```

Ensure that these properties are nonvacuous.

Include positive examples demonstrating that a valid supported transaction can actually satisfy the approval predicate.

### 12.10 Proof integrity

For every theorem claimed as complete:

- Compile it with the pinned Lean toolchain.
- Inspect its dependencies with `#print axioms`.
- Reject `sorryAx` and project-defined unproved axioms.
- Avoid `native_decide` and compiler-trusting proof shortcuts for audited security theorems.
- Document the remaining trusted foundations.

Use Lean's official guidance on axiom dependencies and proof checking. [lean-lang.org](https://lean-lang.org/doc/reference/latest/Axioms/?utm_source=chatgpt.com)

Create `docs/verification.md` containing a table with the following columns.

| Property | Module | Theorem | Status | Assumptions | Test coverage |
|---|---|---|---|---|---|

Use these statuses consistently:

- Formally proved.
- Partially proved.
- Tested only.
- Assumed.
- Deferred.

Never describe the entire parser or hardware wallet as formally verified unless the relevant end-to-end properties have actually been established.

---

## 13. Lean-to-Rust bridge

For the first milestone, implement Lean as a standalone executable communicating with Rust through a versioned JSON protocol over standard input and output.

This avoids premature embedded FFI complexity and makes testing straightforward.

The Lean executable should support invocation similar to:

```bash
cd lean
lake build
lake exe proofboy
```

### Example request

```json
{
  "schemaVersion": 1,
  "requestId": "demo-001",
  "inputType": "transaction",
  "encoding": "hex",
  "payload": "<serialized transaction bytes>",
  "selectedSigner": "<base58 public key>",
  "cluster": "devnet",
  "lookupTables": []
}
```

### Example successful response

```json
{
  "schemaVersion": 1,
  "requestId": "demo-001",
  "status": "ok",
  "version": "legacy",
  "feePayer": "<base58 public key>",
  "requiredSigners": [
    "<base58 public key>"
  ],
  "instructionCount": 1,
  "instructions": [
    {
      "index": 0,
      "program": "System Program",
      "programId": "11111111111111111111111111111111",
      "type": "solTransfer",
      "source": "<base58 public key>",
      "destination": "<base58 public key>",
      "lamports": "1250000000",
      "displayAmount": "1.25 SOL"
    }
  ],
  "warnings": [],
  "blockers": [],
  "approvalEligible": true
}
```

### Example failure response

```json
{
  "schemaVersion": 1,
  "requestId": "demo-002",
  "status": "error",
  "error": {
    "code": "INVALID_ACCOUNT_INDEX",
    "offset": 154,
    "message": "Instruction references an unavailable account."
  },
  "approvalEligible": false
}
```

Requirements:

- Define and document the JSON schema.
- Enforce bounded request and response sizes.
- Validate request IDs.
- Reject missing critical fields.
- Reject unsupported schema versions.
- Keep diagnostic output separate from machine-readable output.
- Handle Lean process failures safely.
- Treat malformed responses as approval blockers.
- Prevent stale responses from authorizing newer transactions.

The Rust application must never elevate an ineligible Lean review to an eligible one.

---

## 14. Desktop handheld simulator

Build an interactive Rust terminal simulator using `ratatui` and `crossterm`, or a lightweight graphical alternative if it produces a substantially better result without unnecessary complexity.

The simulator should feel like a small, premium retro handheld hardware wallet.

### Visual design

Use:

- Dark charcoal device body.
- Muted off-white display text.
- Green confirmation indicators.
- Amber warning indicators.
- Red blocking indicators.
- Pixel-inspired typography where practical.
- Clear borders and consistent alignment.
- Minimal visual clutter.
- A display layout inspired by a 160 × 144 pixel handheld screen.

Create an original visual identity.

### Required screens

1. Boot screen.
2. Mode selection screen.
3. Wallet home screen.
4. Transaction received screen.
5. Transaction overview.
6. Individual instruction review.
7. Recipient address review.
8. Account permissions review.
9. Fee information.
10. Warning screen.
11. Final approval screen.
12. Rejection screen.
13. Simulated approval result.

### Example transaction screen

```text
┌──────────────────────────┐
│ PROOFBOY       SOLANA    │
│──────────────────────────│
│                          │
│       SEND SOL           │
│                          │
│       1.25 SOL           │
│                          │
│ To                       │
│ 7xKp9m...K2wQ            │
│                          │
│ System Program           │
│                          │
│       1 / 4              │
│                          │
│ B Reject       A Next    │
└──────────────────────────┘
```

### Example address verification screen

```text
┌──────────────────────────┐
│ VERIFY RECIPIENT         │
│──────────────────────────│
│                          │
│ Full address             │
│                          │
│ <first address segment>  │
│ <next address segment>   │
│ <remaining segment>      │
│                          │
│ Check every character    │
│                          │
│       2 / 4              │
│                          │
│ B Back         A Next    │
└──────────────────────────┘
```

### Example blocked screen

```text
┌──────────────────────────┐
│ APPROVAL BLOCKED         │
│──────────────────────────│
│                          │
│ Unknown instruction      │
│                          │
│ Program cannot be        │
│ safely interpreted.      │
│                          │
│ Instruction 2 of 3       │
│                          │
│                          │
│ B Reject    A Inspect    │
└──────────────────────────┘
```

### Navigation

Support:

| Keyboard input | Device equivalent |
|---|---|
| Arrow keys | Directional pad |
| Z | A button |
| X | B button |
| Enter | Start |
| Tab | Select |
| Escape | Cancel or exit |

Implement navigation as an explicit state machine.

For approval:

- Require the user to review all mandatory pages.
- Require a deliberate final confirmation.
- Allow rejection from every transaction review stage.
- Never approve through ordinary navigation alone.
- Prevent approval when there are blocking warnings.
- Invalidate the review whenever transaction bytes, signer identity, or relevant lookup information changes.
- Reset the session after approval, rejection, or cancellation.

The initial simulator must never load real private keys or broadcast transactions.

Display a permanent `SIMULATOR` or `DEMO` indicator.

---

## 15. Signing architecture and security boundaries

Create an interface for future signing functionality.

For example:

```rust
pub trait SigningBackend {
    fn public_key(&self) -> Result<[u8; 32], SignerError>;

    fn sign_reviewed_message(
        &mut self,
        request: ApprovedReview,
    ) -> Result<SigningResult, SignerError>;
}
```

Implement only a `MockSigningBackend` during the first milestone.

It should record simulated approval events and demonstrate which original message bytes would have been authorized.

Do not generate real signatures or manage real funds.

Ensure the eventual signing design binds approval to:

- Exact original serialized message bytes.
- Selected signing public key.
- Review session identity.
- Address-resolution context.
- Applicable network context.
- Approval-policy version.

The message supplied to a future Ed25519 signing operation must be the original serialized Solana message, including the v0 version prefix where applicable.

Do not sign:

- A JSON summary.
- A reserialized transaction.
- Display text.
- The signature envelope.
- An arbitrary host-supplied hash in place of the actual message.

Document the distinction between review-session binding and the bytes required by the Solana signing protocol.

---

## 16. Threat model

Create a detailed `docs/threat-model.md`.

Analyze at least these scenarios.

| Threat | Required mitigation |
|---|---|
| Malicious host supplies misleading transaction summary | Independently parse raw bytes |
| Transaction changes after review | Invalidate approval and restart review |
| Fake program mimics System Program instruction | Match exact program ID |
| Hidden second instruction | Review every instruction in order |
| Incorrect lookup-table resolution | Authenticate or block |
| Unknown program invocation | Explicit warning and approval block |
| Incorrect token decimals | Preserve raw amount and identify provenance |
| Spoofed token symbol | Never trust host-supplied identity |
| Integer overflow | Checked arithmetic and formal bounds |
| Noncanonical encoding | Strict parser rejection |
| Malformed binary input | Total parser and structured errors |
| Excessive allocation | Resource limits before allocation |
| Truncated recipient address | Mandatory full-address review |
| Stale approval | Session invalidation |
| Compromised gaming subsystem | Future hardware isolation |
| Malicious cartridge | No access to signing secrets |
| Compromised display path | Future trusted display ownership |
| Firmware replacement | Future authenticated boot and updates |

Explicitly document which protections exist in the first milestone and which depend on future hardware.

Treat the gaming subsystem, cartridge interface, external communication layer, and host application as untrusted relative to the signing subsystem.

---

## 17. Testing strategy

Implement comprehensive tests across Lean and Rust.

### 17.1 Valid fixtures

Generate deterministic, reproducible serialized transactions using official Solana SDK libraries.

Include:

1. Legacy transaction transferring one lamport.
2. Legacy transaction transferring 1 SOL.
3. Legacy transaction transferring 1.25 SOL.
4. Transaction with a different fee payer and transfer source.
5. Multiple SOL transfers to different recipients.
6. Zero-value transfer.
7. Self-transfer.
8. Maximum `u64` transfer amount.
9. Classic SPL Token Transfer.
10. Classic SPL Token TransferChecked.
11. TransferChecked with six decimals.
12. TransferChecked with nine decimals.
13. Version 0 transaction without lookup tables.
14. Version 0 transaction using a writable lookup address.
15. Version 0 transaction using multiple lookup tables.
16. Version 0 transaction with mixed writable and readonly loaded accounts.
17. Compute-budget instructions followed by a SOL transfer.
18. Partially signed transaction.

Fixtures may represent syntactically valid requests that would fail during execution. Label those cases accurately.

### 17.2 Malformed fixtures

Include:

- Empty input.
- Truncated signatures.
- Invalid signature count.
- Truncated public key.
- Truncated blockhash.
- Invalid message header.
- Invalid program index.
- Invalid account index.
- Invalid lookup index.
- Empty individual lookup entry.
- Unsupported version.
- Invalid compact-u16.
- Compact-u16 overflow.
- Noncanonical short-vector encoding.
- Incorrect transfer discriminator.
- Incorrect instruction data length.
- Unexpected trailing bytes.
- Oversized transaction.
- Excessive declared vector lengths.

### 17.3 Adversarial semantic fixtures

Include:

- Fake program with valid System Program transfer data.
- Legitimate SOL transfer followed by an unknown program.
- Legitimate SOL transfer followed by a token authority change.
- Untrusted lookup-table recipient substitution.
- Hidden second transfer to a different recipient.
- Token amount exceeding JavaScript's safe-integer range.
- Misleading token metadata.
- Unsupported Token-2022 extension behavior.
- Transaction referencing a different signing key.
- Transaction replacement after review.
- Stale Lean response for a previous request.
- Address pairs sharing identical visible prefixes and suffixes.
- Instructions containing repeated account references.

### 17.4 Differential testing

Create a Rust reference-testing crate using official Solana SDK libraries.

For supported transactions, compare the Lean result against independently decoded values for:

- Transaction version.
- Signature count.
- Header.
- Static account keys.
- Blockhash.
- Program indices.
- Instruction accounts.
- Instruction data.
- Lookup-table references.
- Resolved addresses.
- Transfer source.
- Transfer destination.
- Transfer amount.
- Token mint.
- Token decimals.

Document cases where the wallet intentionally enforces a stricter acceptance profile than the SDK or runtime.

### 17.5 Property-based testing

Use Rust `proptest` or an equivalent framework.

Test:

- Arbitrary byte inputs.
- Random valid transfer amounts.
- Random public keys.
- Canonical short-vector lengths.
- Truncated valid inputs.
- Targeted byte mutations.
- Random instruction ordering.
- Multiple lookup-table combinations.

Test that malformed inputs cannot crash the application or produce a misleading eligible review.

Add a repeatable randomized testing command with a fixed seed.

### 17.6 UI and integration testing

Include golden tests for rendered transaction pages.

Verify:

- Exact displayed amounts.
- Correct recipient segmentation.
- Full public-key reconstruction.
- Mandatory review-page progression.
- Approval disabled for unsupported transactions.
- Rejection behavior.
- Review invalidation.
- Safe behavior following Lean process failure.

---

## 18. Embedded deployment considerations

The long-term goal is execution on portable hardware.

Design the software with the following constraints in mind:

- Limited RAM.
- Limited persistent storage.
- Small display.
- Limited stack space.
- Deterministic resource usage.
- Restricted dynamic allocation.
- No network dependency during transaction review.
- Hardware-isolated signing keys.

Investigate and document the feasibility of three future deployment approaches.

### Approach A — Native Lean-generated C

- Compile the Lean parser to C.
- Investigate the Lean runtime requirements.
- Evaluate cross-compilation feasibility.
- Measure code size, heap usage, stack requirements, and runtime dependencies.

### Approach B — Verified Lean specification with Rust embedded implementation

- Maintain Lean as the formal specification and reference implementation.
- Implement a resource-constrained Rust parser.
- Differentially test both implementations.
- Investigate a future refinement or equivalence proof.

Clearly state that Lean proofs do not automatically establish correctness of a separately written Rust implementation.

### Approach C — Dedicated application processor

- Run the Lean implementation on a more capable isolated processor.
- Keep the FPGA responsible for gaming.
- Use a dedicated signing component for private-key protection.
- Establish exclusive ownership of the display and physical confirmation buttons during wallet mode.

Do not assume that a standard Lean executable can run directly on an ESP32.

Document actual technical requirements and unresolved deployment challenges.

---

## 19. Implementation sequence

Execute the following tasks in order, keeping the repository buildable after each major stage.

### Phase 1 — Repository and environment

1. Inspect the existing repository.
2. Preserve unrelated existing work.
3. Check available Lean, Lake, Rust, and Cargo versions.
4. Install missing dependencies where permitted.
5. Initialize the Lean package.
6. Initialize the Rust workspace.
7. Pin toolchains and dependencies.
8. Create build and test commands.
9. Verify a minimal Lean executable and Rust executable both compile.

### Phase 2 — Lean binary parser

1. Implement fixed-size byte types.
2. Implement the bounded cursor.
3. Implement structured errors.
4. Implement little-endian integer decoding.
5. Implement compact-u16 decoding.
6. Implement canonical compact-u16 encoding.
7. Write unit tests.
8. Prove the initial cursor and decoding properties.

### Phase 3 — Solana transaction parser

1. Implement message headers.
2. Implement static account parsing.
3. Implement compiled instruction parsing.
4. Implement legacy messages.
5. Implement v0 messages.
6. Implement transaction envelopes.
7. Implement structural validation.
8. Implement exact original-message preservation.
9. Implement address lookup table resolution.
10. Write valid and malformed transaction tests.

### Phase 4 — Semantic interpretation

1. Implement the program registry.
2. Implement System Program Transfer.
3. Implement SPL Token Transfer.
4. Implement SPL Token TransferChecked.
5. Implement Token-2022 identification and blocking.
6. Implement compute-budget instruction decoding.
7. Implement unknown-program classification.
8. Implement exact monetary formatting.
9. Implement the review model.
10. Implement approval eligibility rules.

### Phase 5 — Formal verification

1. Prove cursor bounds and exact reads.
2. Prove core integer decoding properties.
3. Prove short-vector correctness properties.
4. Prove whole-input consumption.
5. Prove System Program transfer soundness.
6. Prove System Program transfer completeness for the supported profile.
7. Prove review-field correspondence.
8. Prove critical approval-policy properties.
9. Add token and lookup-resolution proofs where practical.
10. Audit theorem axiom dependencies.

### Phase 6 — Integration

1. Implement the Lean JSON bridge.
2. Create JSON schemas.
3. Implement the Rust subprocess adapter.
4. Implement deterministic SDK-based fixture generation.
5. Implement differential tests.
6. Verify end-to-end parsing and review generation.

### Phase 7 — Handheld simulator

1. Build the terminal interface.
2. Implement the screen state machine.
3. Implement fixture selection.
4. Implement transaction overview pages.
5. Implement full-address inspection.
6. Implement instruction-by-instruction review.
7. Implement warning and blocking screens.
8. Implement physical-button-style navigation.
9. Implement simulated approval and rejection.
10. Test review-session binding.

### Phase 8 — Quality assurance and documentation

1. Run all builds.
2. Run all Lean tests.
3. Run all Rust tests.
4. Run differential tests.
5. Run randomized tests.
6. Run formatting and linting.
7. Resolve compilation and test failures.
8. Complete the verification matrix.
9. Complete the threat model.
10. Document how to run the working simulator.

---

## 20. First milestone acceptance criteria

The first milestone is complete only when the following requirements are satisfied.

### Functional requirements

- [ ] The repository builds from a clean checkout using documented commands.
- [ ] Lean parses complete legacy Solana transactions.
- [ ] Lean parses legacy serialized messages.
- [ ] Lean parses complete v0 transactions.
- [ ] Lean parses v0 serialized messages.
- [ ] Lean resolves multiple pinned address lookup tables correctly.
- [ ] Lean rejects malformed and noncanonical supported-format inputs.
- [ ] Lean preserves the exact serialized message bytes.
- [ ] Lean identifies System Program transfers.
- [ ] Lean identifies classic SPL Token transfers.
- [ ] Lean identifies classic SPL Token TransferChecked instructions.
- [ ] Lean formats SOL and token amounts exactly.
- [ ] Lean identifies unsupported instructions.
- [ ] Lean produces structured transaction summaries.
- [ ] Rust consumes the Lean-generated summaries.
- [ ] The simulator displays every transaction instruction.
- [ ] The simulator supports approval and rejection.
- [ ] Unsupported transactions cannot be approved.
- [ ] Untrusted lookup data cannot authorize a transaction.
- [ ] The simulator never uses real private keys.

### Minimum formal verification requirements

- [ ] Successful byte reads preserve cursor bounds.
- [ ] Successful byte reads return the correct original bytes.
- [ ] At least one complete little-endian integer decoding correctness theorem is proved.
- [ ] Compact-u16 decoding has a proved range or round-trip property.
- [ ] Successful top-level parsing consumes the entire input.
- [ ] System Program Transfer soundness is formally proved.
- [ ] Displayed SOL transfer fields correspond to the decoded instruction.
- [ ] Unknown instructions prevent approval.
- [ ] Untrusted lookup addresses prevent approval.
- [ ] Eligible reviews contain only supported instructions.
- [ ] Positive approval examples establish nonvacuity.
- [ ] All completed proofs compile without `sorry` or custom axioms.

### Quality requirements

- [ ] Deterministic valid transaction fixtures are included.
- [ ] Malformed transaction fixtures are included.
- [ ] Adversarial semantic fixtures are included.
- [ ] Differential tests against official Solana libraries pass.
- [ ] The simulator handles invalid input without crashing.
- [ ] Lean and Rust build commands are documented.
- [ ] The verification coverage matrix is accurate.
- [ ] Security assumptions and remaining limitations are documented.
- [ ] No unsupported functionality is presented as complete.

---

## 21. Expected developer experience

Provide convenient commands equivalent to:

```bash
# Build the entire project
make build

# Run all tests
make test

# Build and check Lean proofs
make verify

# Generate deterministic Solana fixtures
make fixtures

# Run differential tests
make differential

# Launch the handheld simulator
make demo
```

Also provide direct commands for users without Make.

For example:

```bash
cd lean
lake build
lake exe proofboy
```

```bash
cargo build --workspace
cargo test --workspace
cargo run -p proofboy-simulator
```

Support a command such as:

```bash
cargo run -p proofboy-simulator -- \
  --fixture legacy-sol-transfer
```

And:

```bash
cargo run -p proofboy-simulator -- \
  --fixture v0-multiple-lookups
```

And:

```bash
cargo run -p proofboy-simulator -- \
  --fixture malicious-hidden-instruction
```

Provide Windows PowerShell alternatives where appropriate.

Ensure every documented command actually works before marking it complete.

---

## 22. Authoritative technical references

Consult the following primary sources during implementation.

### Solana

- [Solana transaction structure](https://solana.com/docs/core/transactions/transaction-structure)
- [Solana versioned transactions](https://solana.com/docs/core/transactions/versioned-transactions)
- [Solana instruction structure](https://solana.com/docs/core/instructions/instruction-structure)
- [Solana token transfers](https://solana.com/docs/tokens/basics/transfer-tokens)
- [Solana SDK repository](https://github.com/anza-xyz/solana-sdk)
- [Agave repository](https://github.com/anza-xyz/agave)
- [Solana Token Program](https://github.com/solana-program/token)
- [Token-2022 repository](https://github.com/solana-program/token-2022)

### Rust implementation references

- [solana-message](https://docs.rs/solana-message/)
- [solana-transaction](https://docs.rs/solana-transaction/)
- [solana-short-vec](https://docs.rs/solana-short-vec/)
- [solana-system-interface](https://docs.rs/solana-system-interface/)
- [spl-token-interface](https://docs.rs/spl-token-interface/)
- [spl-token-2022-interface](https://docs.rs/spl-token-2022-interface/)

### Lean 4

- [Lean 4 repository](https://github.com/leanprover/lean4)
- [Lean language reference](https://lean-lang.org/doc/reference/latest/)
- [Theorem Proving in Lean 4](https://lean-lang.org/theorem_proving_in_lean4/)
- [Functional Programming in Lean](https://lean-lang.org/functional_programming_in_lean/)
- [Mathlib4](https://github.com/leanprover-community/mathlib4)

Verify implementation details against the actual pinned dependency versions.

If an assumption in this project description conflicts with the authoritative protocol implementation, document the discrepancy and implement the correct behavior while preserving the intended security policy.

---

## 23. Development rules for Codex

Follow these instructions throughout development.

- Write complete, compiling source files.
- Do not provide pseudocode in place of required functionality.
- Do not fabricate library APIs.
- Inspect installed package versions and source definitions when necessary.
- Compile Lean code frequently.
- Check theorem statements using Lean itself.
- Resolve compiler errors before building dependent modules.
- Keep functions small and composable.
- Prefer explicit error types over ambiguous return values.
- Prioritize correctness and auditability over premature optimization.
- Avoid unnecessary architectural complexity.
- Never silently weaken security requirements to make a test pass.
- Never remove a failing test without understanding the failure.
- Never replace a required proof with an assumption.
- Never mark a feature complete merely because its interface exists.
- Do not introduce real private-key management, mainnet broadcasting, or production signing during this milestone.
- Maintain a short implementation progress checklist in the repository.
- Continue working autonomously through routine engineering decisions.

If a formal proof becomes difficult, isolate the underlying mathematical problem, simplify the representation, introduce intermediate lemmas, and continue working on independent components.

If a specific proof remains incomplete, record its exact status and dependencies without inserting a fake proof.

---

## 24. Final deliverables

When the implementation is complete, provide a concise engineering report containing:

1. A summary of the implemented architecture.
2. The repository structure.
3. Exact build and execution commands.
4. A list of supported transaction formats.
5. A list of supported program instructions.
6. The formal verification results, including theorem names.
7. Actual test results and test counts.
8. A demonstration of the simulator using a valid SOL transfer.
9. A demonstration using a v0 transaction with lookup tables.
10. A demonstration of a malicious or unsupported transaction being blocked.
11. Remaining security assumptions.
12. Remaining verification work.
13. Recommended next steps toward physical hardware integration.

Be precise about what has been implemented, tested, formally proved, and deferred.

**Begin now by inspecting the repository and development environment, initializing the Lean 4 and Rust projects, and implementing the bounded binary parser with its first machine-checked correctness proofs. Continue through the remaining phases until a working, tested, end-to-end handheld transaction-review simulator exists.**