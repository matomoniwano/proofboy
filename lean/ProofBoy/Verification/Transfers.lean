import ProofBoy.Review.Interpreter
import ProofBoy.Verification.Bytes

namespace ProofBoy

/-- Positional base-256 sum, independent of the executable fold. -/
def value8 (a b c d e f g h : UInt8) : Nat :=
  a.toNat + b.toNat * 256 + c.toNat * 65536 + d.toNat * 16777216 +
    e.toNat * 4294967296 + f.toNat * 1099511627776 + g.toNat * 281474976710656 +
    h.toNat * 72057594037927936

def SystemTransferSpec (i : ResolvedInstruction) (p : Payment) : Prop :=
  i.programId = "11111111111111111111111111111111" ∧
  ∃ (s t : Account) (a b c d e f g h : UInt8),
    i.refs = [s,t] ∧ s.signer = true ∧ s.writable = true ∧ t.writable = true ∧
    i.raw.data = [2,0,0,0,a,b,c,d,e,f,g,h] ∧
    p.source = s.key ∧ p.destination = t.key ∧ p.amount = value8 a b c d e f g h

theorem system_transfer_sound {i : ResolvedInstruction} {p : Payment}
    (dec : decodeSystem i = some p) : SystemTransferSpec i p := by
  unfold decodeSystem at dec
  split at dec
  · rename_i hid
    split at dec
    · rename_i s t a b c d e f g h hr hd
      split at dec
      · rename_i perms
        cases dec
        simp only [Bool.and_eq_true] at perms
        exact ⟨hid,s,t,a,b,c,d,e,f,g,h,hr,perms.1.1,perms.1.2,perms.2,hd,
          rfl,rfl,decodeU64LE_correct ..⟩
      · contradiction
    · contradiction
  · contradiction

theorem system_transfer_complete {i : ResolvedInstruction} {p : Payment}
    (spec : SystemTransferSpec i p) : decodeSystem i = some p := by
  obtain ⟨hid,s,t,a,b,c,d,e,f,g,h,hr,hs,hw,ht,hd,hsrc,hdst,hval⟩ := spec
  unfold decodeSystem
  change i.programId = systemId at hid
  rw [if_pos hid,hr,hd]
  cases p
  simp_all only [Bool.and_self, ↓reduceIte, decodeU64LE_correct, value8]

theorem system_effect_sound {i : ResolvedInstruction} {p : Payment}
    (claim : interpret i = .sol p) : SystemTransferSpec i p := by
  unfold interpret at claim
  split at claim
  · contradiction
  split at claim
  · rename_i q hq
    cases claim
    exact system_transfer_sound hq
  split at claim
  · contradiction
  unfold otherEffect at claim
  split at claim
  · split at claim <;> contradiction
  · repeat' first | split at claim | contradiction

/-- Review correspondence for a particular indexed instruction of the validated input.
    The two account references are resolved from its own original account indices. -/
theorem displayed_sol_transfer_matches_instruction {r : Resolved} {n : Nat}
    {raw : Instruction} {view : TransferView}
    (atIndex : r.validated.tx.instructions[n]? = some raw)
    (shown : (reviewAt r n raw).solView = some view) :
    ∃ p, SystemTransferSpec (bindInstruction r raw) p ∧
      view.source = p.source ∧ view.destination = p.destination ∧
      view.rawAmount = toString p.amount ∧ view.displayAmount = solAmount p.amount ∧
      view.selfTransfer = (p.source == p.destination) ∧
      (reviewAt r n raw).origin.raw ∈ r.validated.tx.instructions := by
  simp only [reviewAt, ReviewedInstruction.solView] at shown
  split at shown
  · rename_i p he
    cases shown
    exact ⟨p,system_effect_sound he,rfl,rfl,rfl,rfl,rfl,List.mem_of_getElem? atIndex⟩
  · contradiction

theorem system_transfer_references {r : Resolved} {raw : Instruction} {p : Payment}
    (spec : SystemTransferSpec (bindInstruction r raw) p) :
    r.validated.tx.staticAccounts[raw.programIdIndex]? = some systemId ∧
    ∃ j k src dst, raw.accountIndices = [j,k] ∧
      r.accounts[j]? = some src ∧ r.accounts[k]? = some dst ∧
      src.key = p.source ∧ dst.key = p.destination ∧
      src.signer = true ∧ src.writable = true ∧ dst.writable = true := by
  obtain ⟨hid,s,t,_,_,_,_,_,_,_,_,hr,hs,hw,ht,_,hsrc,hdst,_⟩ := spec
  simp only [bindInstruction] at hid hr
  constructor
  · cases hp : r.validated.tx.staticAccounts[raw.programIdIndex]? with
    | none => rw [hp] at hid; contradiction
    | some id => rw [hp] at hid; exact congrArg some hid
  · obtain ⟨j,ks,hidx,hj,hr'⟩ := List.map_eq_cons_iff.mp hr
    obtain ⟨k,tail,hks,hk,hnil⟩ := List.map_eq_cons_iff.mp hr'
    have nil := List.map_eq_nil_iff.mp hnil
    refine ⟨j,k,s,t,by rw [hidx,hks,nil],?_,?_,hsrc.symm,hdst.symm,hs,hw,ht⟩
    · cases ht' : r.accounts[j]? with
      | none => rw [ht'] at hj; rw [← hj] at hs; contradiction
      | some src => rw [ht'] at hj; exact congrArg some hj
    · cases ht' : r.accounts[k]? with
      | none => rw [ht'] at hk; rw [← hk] at ht; contradiction
      | some dst => rw [ht'] at hk; exact congrArg some hk

/-- Both token profiles share account and integer constraints, but differ
    in arity and the provenance of mint and decimals. -/
def TokenSpec (i : ResolvedInstruction) (p : TokenPayment) : Prop :=
  i.programId = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA" ∧
  ∃ (s t k : Account) (a b c d e f g h : UInt8),
    s.writable = true ∧ t.writable = true ∧ k.signer = true ∧
    p.source = s.key ∧ p.destination = t.key ∧ p.authority = k.key ∧
    p.amount = value8 a b c d e f g h ∧
    ((i.refs = [s,t,k] ∧ i.raw.data = [3,a,b,c,d,e,f,g,h] ∧ p.checked = none) ∨
      ∃ m prec, i.refs = [s,m,t,k] ∧ i.raw.data = [12,a,b,c,d,e,f,g,h,prec] ∧
        p.checked = some (m.key,prec))

theorem token_transfer_sound {i : ResolvedInstruction} {p : TokenPayment}
    (dec : decodeToken i = some p) : TokenSpec i p := by
  unfold decodeToken at dec
  split at dec
  · rename_i hid
    split at dec
    · rename_i s t k a b c d e f g h hr hd
      split at dec
      · rename_i perms
        cases dec
        simp only [Bool.and_eq_true] at perms
        exact ⟨hid,s,t,k,a,b,c,d,e,f,g,h,perms.1.1,perms.1.2,perms.2,
          rfl,rfl,rfl,decodeU64LE_correct ..,Or.inl ⟨hr,hd,rfl⟩⟩
      · contradiction
    · rename_i s m t k a b c d e f g h prec hr hd
      split at dec
      · rename_i perms
        cases dec
        simp only [Bool.and_eq_true] at perms
        exact ⟨hid,s,t,k,a,b,c,d,e,f,g,h,perms.1.1,perms.1.2,perms.2,
          rfl,rfl,rfl,decodeU64LE_correct ..,Or.inr ⟨m,prec,hr,hd,rfl⟩⟩
      · contradiction
    · contradiction
  · contradiction

theorem token_transfer_checked_sound {i : ResolvedInstruction} {p : TokenPayment}
    {mint : String} {digits : UInt8} (dec : decodeToken i = some p)
    (chk : p.checked = some (mint,digits)) :
    ∃ s m t k a b c d e f g h, i.refs = [s,m,t,k] ∧ m.key = mint ∧
      i.raw.data = [12,a,b,c,d,e,f,g,h,digits] ∧ p.amount = value8 a b c d e f g h := by
  obtain ⟨_,s,t,k,a,b,c,d,e,f,g,h,_,_,_,_,_,_,v,layout⟩ := token_transfer_sound dec
  rcases layout with ⟨_,_,none⟩ | ⟨m,prec,hr,hd,hc⟩
  · simp [chk] at none
  · rw [chk] at hc
    cases hc
    exact ⟨s,m,t,k,a,b,c,d,e,f,g,h,hr,rfl,hd,v⟩

theorem unchecked_transfer_does_not_invent_mint {i : ResolvedInstruction} {p : TokenPayment}
    (dec : decodeToken i = some p) (tag : i.raw.data.head? = some 3) : p.checked = none := by
  obtain ⟨_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,_,layout⟩ := token_transfer_sound dec
  rcases layout with ⟨_,_,none⟩ | ⟨_,_,_,hd,_⟩
  · exact none
  · rw [hd] at tag
    exact False.elim ((by decide : (12 : UInt8) ≠ 3) (Option.some.inj tag))

theorem displayed_token_amount_correct {i : ResolvedInstruction} {p : TokenPayment}
    (dec : decodeToken i = some p) :
    ∃ a b c d e f g h, i.raw.data.tail.take 8 = [a,b,c,d,e,f,g,h] ∧
      (tokenFields p).rawAmount = toString (value8 a b c d e f g h) ∧
      (tokenFields p).displayAmount = (match p.checked with
        | none => toString (value8 a b c d e f g h) ++ " raw units"
        | some (_,digits) => decimalAmount (value8 a b c d e f g h) digits) := by
  obtain ⟨_,_,_,_,a,b,c,d,e,f,g,h,_,_,_,_,_,_,v,layout⟩ := token_transfer_sound dec
  refine ⟨a,b,c,d,e,f,g,h,?_,?_,?_⟩
  · rcases layout with ⟨_,hd,_⟩ | ⟨_,_,_,hd,_⟩ <;> rw [hd] <;> rfl
  · simp [tokenFields, v]
  · cases hc : p.checked <;> simp [tokenFields, hc, v]

end ProofBoy
