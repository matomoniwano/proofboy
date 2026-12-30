# Working on ProofBoy

- Lean is the authoritative review and policy implementation. Keep SDK decoding confined to fixtures and independent tests.
- Preserve original bytes, instruction order, duplicate operands and explicit provenance. Never elevate a host-supplied trust label.
- Require complete packet consumption, exact supported layouts, bounded allocations and explicit error results. Keep unsupported actions inspectable and blocked.
- Keep executable Lean functions total. Use kernel-checked proofs without project axioms or compiler evaluation shortcuts. Import new verification and test modules from `lean/ProofBoy.lean`. Add named theorems under namespace `ProofBoy` and include each in the verification matrix.
- From the repository root, build Lean before Rust integration tests. Run `make verify`, `make test` and `make lint`. Rebuild the SDK corpus with `make fixtures` after an intentional generator change. Review fixture diffs.
- A future signing API must consume a single-use approval tied to the original message and full review context. This milestone is mock-only. Keep private keys, production signing, broadcasts and live chain dependencies out of the simulator.
- Document changes to the trust boundary, policy version, schemas and UI together. Report limitations and failed checks explicitly.
