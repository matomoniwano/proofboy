import ProofBoy.Verification.Policy
import ProofBoy.Verification.Transfers
import ProofBoy.Verification.Wire

namespace ProofBoy

theorem review_preserves_order (r : Review) :
    r.instructions.map (fun i => i.origin.raw) = r.tx.instructions := by
  simp [Review.instructions, List.map_map, Function.comp_def, reviewAt, bindInstruction]

theorem review_index_correct {r : Review} {i : Instruction} {n : Nat}
    (hi : r.tx.instructions[n]? = some i) :
    r.instructions[n]? = some (reviewAt r.resolved n i) := by
  simp [Review.instructions, List.getElem?_zipIdx, hi]

/-- An arbitrary unknown program (including Token-2022) cannot acquire
    approval by reusing a supported layout. -/
theorem unknown_program_blocks_approval {r : Review} {i : Instruction} {n : Nat}
    (hi : r.tx.instructions[n]? = some i)
    (hs : (bindInstruction r.resolved i).programId ≠ systemId)
    (ht : (bindInstruction r.resolved i).programId ≠ tokenId)
    (hc : (bindInstruction r.resolved i).programId ≠ computeId) :
    r.eligible = false := by
  have mem := List.mem_of_getElem? (review_index_correct (r := r) hi)
  have bad : ∃ why, (reviewAt r.resolved n i).effect = .unsupported why := by
    simp only [reviewAt, interpret, decodeSystem, decodeToken, hs, ht, hc, if_false, otherEffect]
    repeat' first | split | exact ⟨_,rfl⟩
  exact unknown_instruction_blocks_approval mem bad.choose_spec

theorem supplied_lookup_blocks_approval {r : Review} {v : Validated} {tables : List Table}
    {t : Table} {ref : LoadedRef} {w : Bool}
    (ok : resolve v tables = .ok r.resolved) (used : ref ∈ refs w v.tx.lookups)
    (host : t ∈ tables) (same : t.key = ref.key) : r.eligible = false := by
  have mem : loadedAccount tables w ref ∈ r.resolved.accounts := by
    rw [(resolve_shape ok).2, assemble]
    apply List.mem_append_right
    cases w
    · apply List.mem_append_right
      exact List.mem_map_of_mem used
    · apply List.mem_append_left
      exact List.mem_map_of_mem used
  exact untrusted_lookup_blocks_approval mem (Or.inl (supplied_address_is_untrusted host same))

/-- Compose ordered review, interpreted effect, original accounts, amount and
    representation for one displayed payment, without assuming eligibility. -/
theorem reviewed_sol_payment {r : Review} {n : Nat}
    {raw : Instruction} {page : ReviewedInstruction} {view : TransferView}
    (hi : r.tx.instructions[n]? = some raw) (hp : r.instructions[n]? = some page)
    (shown : page.solView = some view) :
    ∃ j k src dst a b c d e f g h,
      r.tx.staticAccounts[raw.programIdIndex]? = some systemId ∧
      raw.accountIndices = [j,k] ∧ r.resolved.accounts[j]? = some src ∧
      r.resolved.accounts[k]? = some dst ∧ src.signer = true ∧
      src.writable = true ∧ dst.writable = true ∧
      raw.data = [2,0,0,0,a,b,c,d,e,f,g,h] ∧
      view.source = src.key ∧ view.destination = dst.key ∧
      view.rawAmount = toString (value8 a b c d e f g h) ∧
      view.displayAmount = solAmount (value8 a b c d e f g h) := by
  rw [review_index_correct (r := r) hi] at hp
  cases hp
  obtain ⟨p,spec,hsrc,hdst,hr,hd,_,_⟩ :=
    displayed_sol_transfer_matches_instruction (r := r.resolved) hi shown
  obtain ⟨pid,j,k,s,t,idx,sj,tk,sk,dk,sign,sw,tw⟩ := system_transfer_references spec
  obtain ⟨_,_,_,a,b,c,d,e,f,g,h,_,_,_,_,layout,_,_,val⟩ := spec
  rw [val] at hd hr
  exact ⟨j,k,s,t,a,b,c,d,e,f,g,h,pid,idx,sj,tk,sign,sw,tw,layout,
    hsrc.trans sk.symm,hdst.trans dk.symm,hr,hd⟩

end ProofBoy
