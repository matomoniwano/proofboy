import ProofBoy.Review.Interpreter

namespace ProofBoy

def policyVersion : Nat := 1

def trustedAddress (a : Account) : Bool :=
  !(a.key.isEmpty) && decide (a.trust = .staticKey ∨ a.trust = .pinnedDemo)

namespace Review

def blockers (r : Review) : List String :=
  let conditions := [
    (r.tx.instructions.isEmpty, "No instructions"),
    (!r.signers.contains r.selectedSigner, "Selected key is not a required signer"),
    (r.resolved.duplicates, "Duplicate resolved account keys"),
    (r.resolved.accounts.any (·.trust == .untrusted), "Untrusted lookup address"),
    (!r.resolved.accounts.all trustedAddress, "Missing or unauthenticated address"),
    (r.resolved.accounts.length != r.tx.accountCount, "Incomplete account list"),
    (r.limits.length > 1 || r.prices.length > 1, "Duplicate compute budget setting")]
  (conditions.filterMap fun (fails,msg) => if fails then some msg else none) ++
    (r.instructions.filterMap fun i =>
      match i.effect with
      | .unsupported reason => some s!"Instruction {i.index + 1}: {reason}"
      | _ => none)

/-- Keep the positive allowlist independent of human-readable diagnostics. -/
def eligible (r : Review) : Bool :=
  r.blockers.isEmpty &&
  r.instructions.all (fun i => i.effect.supported) &&
  r.resolved.accounts.all trustedAddress &&
  r.signers.contains r.selectedSigner &&
  !r.instructions.isEmpty

end Review
end ProofBoy
