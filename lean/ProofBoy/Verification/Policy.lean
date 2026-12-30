import ProofBoy.Review.Policy

namespace ProofBoy

variable {r : Review}

theorem approval_implies_successful_validation (_h : r.eligible = true) :
    headerValid r.tx = true ∧ r.tx.instructions.all (programValid r.tx) = true ∧
    r.tx.instructions.all (accountsValid r.tx) = true ∧ r.tx.accountCount ≤ 256 ∧
    (r.tx.signatures.length = r.tx.header.requiredSignatures ∨ r.tx.messageOffset = 0) ∧
    r.tx.rawMessage.length + 1 + 64 * r.tx.header.requiredSignatures ≤ packetLimit :=
  let v := r.resolved.validated
  ⟨v.headerOK, v.programsOK, v.accountsOK, v.countOK, v.signaturesOK, v.sizeOK⟩

theorem approval_implies_all_instructions_supported (h : r.eligible = true) :
    ∀ i ∈ r.instructions, i.effect.supported = true := by
  simp only [Review.eligible, Bool.and_eq_true, List.all_eq_true] at h
  exact h.1.1.1.2

theorem approval_implies_no_blocking_warnings (h : r.eligible = true) : r.blockers = [] := by
  simp only [Review.eligible, Bool.and_eq_true, List.isEmpty_iff] at h
  exact h.1.1.1.1

theorem approval_implies_addresses_resolved (h : r.eligible = true) :
    ∀ a ∈ r.resolved.accounts, trustedAddress a = true := by
  simp only [Review.eligible, Bool.and_eq_true, List.all_eq_true] at h
  exact h.1.1.2

theorem approval_implies_selected_signer_required (h : r.eligible = true) :
    r.selectedSigner ∈ r.signers := by
  simp only [Review.eligible, Bool.and_eq_true, List.contains_iff_mem] at h
  exact h.1.2

theorem approval_implies_nonempty_review (h : r.eligible = true) : r.instructions ≠ [] := by
  intro he
  simp [Review.eligible, he] at h

theorem unknown_instruction_blocks_approval {i : ReviewedInstruction} {why : String}
    (hi : i ∈ r.instructions) (bad : i.effect = .unsupported why) : r.eligible = false := by
  cases ha : r.eligible with
  | false => rfl
  | true => simpa [bad, Effect.supported] using approval_implies_all_instructions_supported ha i hi

theorem untrusted_lookup_blocks_approval {a : Account} (ha : a ∈ r.resolved.accounts)
    (bad : a.trust = .untrusted ∨ a.trust = .unresolved) : r.eligible = false := by
  cases he : r.eligible with
  | false => rfl
  | true =>
    have hh := approval_implies_addresses_resolved he a ha
    rcases bad with h | h <;> simp [trustedAddress, h] at hh

end ProofBoy
