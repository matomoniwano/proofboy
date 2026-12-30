# Deployment options and measurements

## A. Lean-generated C

Lake produced C in `lean/.lake/build/ir` for the actual executable. Ten core modules excluding the bridge, proofs and tests generated 974,650 bytes of C source in this Windows build. This number includes generated helpers and type-class code. Flash requirements depend on the target and linker. Generated functions use Lean objects, reference counting, boxed natural numbers and object allocation. The desktop entry point calls `lean_initialize`, `initialize_Main`, `lean_io_mark_end_initialization` and the task manager. A host embedding must match the toolchain ABI, initialize the relevant modules once and respect ownership. See the [Lean FFI reference](https://lean-lang.org/doc/reference/latest/Run-Time-Code/Foreign-Function-Interface/) and the [pinned runtime source](https://github.com/leanprover/lean4/tree/v4.19.0/src/runtime).

The pinned Windows x64 build links Lean, Init, Std and runtime libraries, C++ support, GMP, libuv and platform services. Its PE imports include UCRT, Windows system libraries, ICU and networking libraries. There is no network request in the review path. A desktop link line does not specify the minimum runtime for an isolated core.

### Measurements

Run `python scripts/profile_windows.py` from a built checkout on Windows x64. It reads the PE header and the OS counters of its own subprocess. A local run with the default Lake build gave a 135,021,056-byte executable with 109,500,928 bytes of PE code. The linker reserved 104,857,600 bytes for the stack and 1,048,576 bytes for the default heap, with 4,096 bytes initially committed to each.

| Request | Peak working set, bytes | Peak private commit, bytes |
|---|---:|---:|
| Legacy SOL | 35,110,912 | 48,107,520 |
| v0 mixed lookup tables | 35,119,104 | 48,091,136 |
| Hidden instruction | 35,086,336 | 48,074,752 |

These are whole-process samples, including runtime and JSON handling. Reserve sizes are not high-water marks. No exact parser-only heap or stack peak was measured on a target. Those remain deployment gates. Rebuild a headless entry point without desktop I/O, collect allocator high-water and live-object counters, use compiler stack-usage reports and task-stack watermarking, and stress maximum vectors, 256 keys, maximal precision and many unknown instructions. Set limits using a target memory map and margin, then test exhaustion and resets.

For an ESP32-class target first establish a supported C/C++ toolchain, word size, ABI, atomics, exception/unwind strategy, memory allocator, required arithmetic and runtime initialization. Replace desktop services or remove them at link time. Assess architecture-specific runtime assumptions and object layouts. The current executable cannot be deployed directly to an ESP32. Cross-compilation and fit are open experiments.

## B. Resource-constrained Rust with a Lean specification

Use borrowed slices into an immutable packet, fixed-capacity key and instruction tables, checked offsets, an explicit workspace and a paged renderer. The transport and state machine should expose narrow interfaces that can move to `no_std`. Keep Lean as the reference and replay the same corpus plus differential fuzzing for every accepted and rejected case. Lean proofs do not automatically cover a separate Rust implementation. Before relying on it, define a refinement relation covering errors, consumed bytes, metadata, effects, policy decisions and display fields. Isolate and review any unsafe device drivers.

## C. Isolated application processor

This is the lowest-change first physical prototype. Run the existing review logic on a processor with measured capacity. Keep the FPGA and cartridge bus electrically separated from its memory and the signing component. A hardware multiplexer gives the review processor exclusive display and button ownership. Provide an unforgeable physical mode indicator. Require an independent reset into wallet mode, verified boot, authenticated updates, rollback protection, disabled production debug and a fail-closed return to gaming.

The signer must authorize only a reviewed original message for its selected device key. Bind session freshness, policy, network and authenticated address context to the decision separately. Verify that the component supports the required message length and Solana signing semantics before selecting it. If context is not authenticated, reject the operation. Do initial fault-injection and power-loss testing with the mock backend and no secrets.

## Prototype exit criteria

1. Capture high-water memory, stack depth and worst-case latency across bounded adversarial inputs on the candidate processor.
2. Demonstrate isolation against cartridge traffic, DMA, mode-switch races, stale frames, display loss and stuck buttons.
3. Authenticate chain context and external state or disable those transaction profiles entirely.
4. Audit the full presentation and decision path, update recovery and supply chain before introducing any real signing capability.
