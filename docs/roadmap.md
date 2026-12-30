# Next milestones

1. **Extend the proof boundary.** Prove the Base58 inverse on fixed-width keys, decimal rendering round trips, preservation of each wire span through decoding, and a correspondence between emitted JSON fields and semantic views. Model approval and cancellation as explicit transitions in Lean.
2. **Measure a physical prototype.** Compare the isolated processor and headless C approaches in [hardware integration](hardware-integration.md). Start with the same mock backend. Reserve the display and physical inputs exclusively in wallet mode.
3. **Authenticate the context.** Device-selected signer, trusted cluster and immutable lookup snapshots must survive a compromised transport. Enforce lifecycle and rollback checks. Remove demo pins from any production policy.
4. **Expand conservatively.** For each new program add a precise account/state specification, SDK fixtures, adversarial tests, rendered pages and a policy proof before considering approval. Keep multisig, Token-2022, authority changes, hooks and swaps blocked until those obligations are met.
5. **Review before custody.** Conduct external review of the parser, UI, hardware isolation, firmware update path and proposed signing protocol. Production keys and broadcasting remain outside the simulator.
