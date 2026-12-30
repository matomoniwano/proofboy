import ProofBoy.Solana.Wire
import ProofBoy.Verification.Bytes
import ProofBoy.Verification.ShortVec

namespace ProofBoy

theorem validate_preserves_transaction {tx : Transaction} {v : Validated}
    (h : validate tx = .ok v) : v.tx = tx := by
  unfold validate at h
  repeat' first | split at h | contradiction
  cases h
  rfl

variable {full : Bool} {input : Bytes} {v : Validated}

theorem parse_framing (h : parseInput full input = .ok v) :
    v.tx.consumed = input.length ∧ v.tx.original = input ∧
    v.tx.messageOffset = (if full then 1 + 64 * v.tx.signatures.length else 0) ∧
    v.tx.rawMessage = input.drop v.tx.messageOffset := by
  unfold parseInput at h
  repeat' first | split at h | contradiction
  all_goals
    rename_i framing
    rw [validate_preserves_transaction h]
    split <;> first | contradiction | exact ⟨framing.2.1.trans framing.1, framing.2.2⟩

theorem parse_success_consumes_all_bytes (h : parseInput full input = .ok v) :
    v.tx.consumed = input.length := (parse_framing h).1

theorem parsed_message_matches_original_slice (h : parseInput full input = .ok v) :
    v.tx.rawMessage = input.drop (if full then 1 + 64 * v.tx.signatures.length else 0) := by
  obtain ⟨_, _, offset, slice⟩ := parse_framing h
  rw [slice, offset]

theorem validated_account_index_in_bounds {i : Instruction} {j : Nat}
    (hi : i ∈ v.tx.instructions) (hj : j ∈ i.accountIndices) :
    j < v.tx.accountCount := by
  have ok := List.all_eq_true.mp v.accountsOK i hi
  unfold accountsValid at ok
  exact of_decide_eq_true (List.all_eq_true.mp ok j hj)

theorem validated_program_is_static {i : Instruction} (hi : i ∈ v.tx.instructions) :
    0 < i.programIdIndex ∧ i.programIdIndex < v.tx.staticAccounts.length := by
  simpa [programValid] using List.all_eq_true.mp v.programsOK i hi

variable {tables : List Table} {r : Resolved}

theorem resolve_shape (ok : resolve v tables = .ok r) :
    r.validated = v ∧ r.accounts = assemble v.tx tables := by
  unfold resolve at ok
  split at ok
  · contradiction
  · cases ok
    exact ⟨rfl, rfl⟩

theorem resolved_static_keys_preserved (ok : resolve v tables = .ok r)
    {i : Nat} {key : String} (hi : v.tx.staticAccounts[i]? = some key) :
    r.accounts[i]? = some (staticAccount v.tx.header v.tx.staticAccounts.length key i) := by
  have hlen : i < v.tx.staticAccounts.length := (List.getElem?_eq_some_iff.mp hi).choose
  rw [(resolve_shape ok).2, assemble, List.getElem?_append_left (by simpa [staticPermissions])]
  simp [staticPermissions, List.getElem?_zipIdx, hi]

theorem lookup_resolution_order_correct (ok : resolve v tables = .ok r) :
    r.accounts.drop v.tx.staticAccounts.length =
      (refs true v.tx.lookups).map (loadedAccount tables true) ++
      (refs false v.tx.lookups).map (loadedAccount tables false) := by
  rw [(resolve_shape ok).2, assemble]
  have len : (staticPermissions v.tx).length = v.tx.staticAccounts.length := by
    simp [staticPermissions]
  rw [← len, List.drop_left]
  rfl

theorem loaded_keys_are_non_signers (ok : resolve v tables = .ok r)
    {a : Account} (ha : a ∈ r.accounts.drop v.tx.staticAccounts.length) :
    a.signer = false := by
  rw [lookup_resolution_order_correct ok] at ha
  simp only [List.mem_append, List.mem_map] at ha
  rcases ha with ⟨_, _, rfl⟩ | ⟨_, _, rfl⟩ <;> rfl

theorem loaded_lookup_index_correct {w : Bool} {ref : LoadedRef}
    {t : Table} {trust : LookupTrust} {key : String}
    (ht : getTable tables ref.key = some (t, trust))
    (hi : t.addresses[ref.index]? = some key) :
    loadedAccount tables w ref = ⟨key, false, w, trust, ref.key, ref.index⟩ := by
  simp [loadedAccount, ht, hi]

theorem refs_length (ls : List Lookup) :
    (refs true ls).length + (refs false ls).length =
      (ls.map fun l => l.writableIndices.length + l.readonlyIndices.length).sum := by
  induction ls with
  | nil => rfl
  | cons x xs ih =>
    simp [refs] at ih ⊢
    omega

theorem resolved_count_correct (ok : resolve v tables = .ok r) :
    r.accounts.length = v.tx.accountCount := by
  rw [(resolve_shape ok).2]
  simp [assemble, staticPermissions, resolvedGroup, Transaction.accountCount, refs_length]

theorem resolved_account_index_correct (ok : resolve v tables = .ok r)
    {i : Instruction} {j : Nat} (hi : i ∈ v.tx.instructions) (hj : j ∈ i.accountIndices) :
    ∃ bound : j < r.accounts.length, r.accounts[j]? = some r.accounts[j] := by
  have bound := validated_account_index_in_bounds hi hj
  rw [← resolved_count_correct ok] at bound
  exact ⟨bound, List.getElem?_eq_getElem bound⟩


theorem parse_success_reaches_end (h : parseInput full input = .ok v) :
    ∃ final, readTransaction full (Cursor.start input) = .ok (v.tx, final) ∧
      final.offset = input.length := by
  unfold parseInput at h
  repeat' first | split at h | contradiction
  all_goals
    rename_i final read _ framing
    rw [validate_preserves_transaction h]
    exact ⟨final, read, framing.1⟩

theorem fee_payer_is_writable_signer (ok : resolve v tables = .ok r) :
    ∃ key, v.tx.staticAccounts[0]? = some key ∧
      r.accounts[0]? = some ⟨key, true, true, .staticKey, "", 0⟩ := by
  have hh := v.headerOK
  simp [headerValid] at hh
  have hn : 0 < v.tx.staticAccounts.length := by omega
  have hk := List.getElem?_eq_getElem hn
  refine ⟨_, hk, ?_⟩
  rw [resolved_static_keys_preserved ok hk]
  have required : 0 < v.tx.header.requiredSignatures := by omega
  have writable : 0 < v.tx.header.requiredSignatures - v.tx.header.readonlySigned := by omega
  simp [staticAccount, required, writable]

theorem supplied_address_is_untrusted {ref : LoadedRef} {w : Bool} {table : Table}
    (host : table ∈ tables) (same : table.key = ref.key) :
    (loadedAccount tables w ref).trust = .untrusted := by
  have present : (tables.find? (·.key == ref.key)).isSome = true :=
    List.find?_isSome.mpr ⟨table, host, by simp [same]⟩
  cases ht : tables.find? (·.key == ref.key) with
  | none => simp [ht] at present
  | some t => simp [loadedAccount, getTable, ht]

end ProofBoy
