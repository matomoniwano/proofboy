import ProofBoy.Core.ShortVec

namespace ProofBoy

theorem shortVec_bounds {xs : Bytes} {n used : Nat}
    (h : decodeShortVec xs = .ok (n, used)) :
    n < 65536 ∧ 1 ≤ used ∧ used ≤ 3 ∧ used ≤ xs.length := by
  rcases xs with _ | ⟨a, _ | ⟨b, _ | ⟨c, tail⟩⟩⟩
  all_goals try have ha := a.toNat_lt
  all_goals try have hb := b.toNat_lt
  all_goals simp only [decodeShortVec] at h
  repeat' first | split at h | contradiction
  all_goals
    simp only [Except.ok.injEq, Prod.mk.injEq] at h
    simp only [List.length_cons]
    omega

theorem shortVec_result_in_range {xs : Bytes} {n used : Nat}
    (h : decodeShortVec xs = .ok (n, used)) : n < 65536 :=
  (shortVec_bounds h).1

theorem shortVec_consumes_at_most_three_bytes {xs : Bytes} {n used : Nat}
    (h : decodeShortVec xs = .ok (n, used)) : used ≤ 3 :=
  (shortVec_bounds h).2.2.1

theorem shortVec_decode_encode (n : Fin 65536) (tail : Bytes) :
    decodeShortVec (encodeShortVec n ++ tail) = .ok (n.val, (encodeShortVec n).length) := by
  unfold encodeShortVec
  dsimp
  split
  · simp [decodeShortVec]
    repeat' first | split | simp only [Except.ok.injEq, Prod.mk.injEq, and_true] | omega
  · split
    · simp [decodeShortVec]
      repeat' first | split | simp only [Except.ok.injEq, Prod.mk.injEq, and_true] | omega
    · simp [decodeShortVec]
      repeat' first | split | simp only [Except.ok.injEq, Prod.mk.injEq, and_true] | omega


/-- Every accepted prefix equals its canonical encoding; no longer alias
    can be a second accepted representation of the same length. -/
theorem shortVec_canonical {xs : Bytes} {n used : Nat}
    (h : decodeShortVec xs = .ok (n, used)) :
    xs.take used = encodeShortVec ⟨n, shortVec_result_in_range h⟩ := by
  have range := shortVec_result_in_range h
  suffices xs.take used = encodeShortVec ⟨n, range⟩ from this
  rcases xs with _ | ⟨a, _ | ⟨b, _ | ⟨c, tail⟩⟩⟩
  all_goals try have ha := a.toNat_lt
  all_goals try have hb := b.toNat_lt
  all_goals simp only [decodeShortVec] at h
  repeat' first | split at h | contradiction
  all_goals
    simp only [Except.ok.injEq, Prod.mk.injEq] at h
    obtain ⟨hn, hu⟩ := h
    subst used
    simp [encodeShortVec]
    repeat' first | split | omega
    all_goals simp only [List.cons.injEq, ← UInt8.toNat_inj] <;> simp <;> omega

end ProofBoy
