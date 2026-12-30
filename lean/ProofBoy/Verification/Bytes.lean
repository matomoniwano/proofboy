import ProofBoy.Core.Cursor

namespace ProofBoy

/-- The mathematical positional expansions are independent of fold direction. -/
theorem decodeU32LE_correct (a b c d : UInt8) :
    decodeLE [a,b,c,d] = a.toNat + b.toNat * 256 + c.toNat * 65536 + d.toNat * 16777216 := by
  simp [decodeLE]
  omega

theorem decodeU64LE_correct (a b c d e f g h : UInt8) :
    decodeLE [a,b,c,d,e,f,g,h] = a.toNat + b.toNat * 256 + c.toNat * 65536 + d.toNat * 16777216
      + e.toNat * 4294967296 + f.toNat * 1099511627776 + g.toNat * 281474976710656
      + h.toNat * 72057594037927936 := by
  simp [decodeLE]
  omega

variable {n : Nat} {field : String} {c c' : Cursor} {b : Bytes}

theorem readBytes_spec (h : readBytes n field c = .ok (b, c')) :
    c'.input = c.input ∧ c'.offset = c.offset + n ∧ c'.offset ≤ c.input.length ∧
      b = (c.input.drop c.offset).take n := by
  unfold readBytes at h
  split at h
  · cases h
    exact ⟨rfl, rfl, by assumption, rfl⟩
  · contradiction

theorem readBytes_preserves_input (h : readBytes n field c = .ok (b, c')) :
    c'.input = c.input := (readBytes_spec h).1

theorem readBytes_advances_exactly (h : readBytes n field c = .ok (b, c')) :
    c'.offset = c.offset + n := (readBytes_spec h).2.1

theorem readBytes_within_bounds (h : readBytes n field c = .ok (b, c')) :
    c'.offset ≤ c.input.length := (readBytes_spec h).2.2.1

theorem readBytes_returns_original_slice (h : readBytes n field c = .ok (b, c')) :
    b = (c.input.drop c.offset).take n := (readBytes_spec h).2.2.2

theorem readBytes_exact_length (h : readBytes n field c = .ok (b, c')) :
    b.length = n := by
  obtain ⟨_, eq, hb, rfl⟩ := readBytes_spec h
  rw [List.length_take, List.length_drop, Nat.min_eq_left (by omega)]

theorem successful_read_never_moves_backwards (h : readBytes n field c = .ok (b, c')) :
    c.offset ≤ c'.offset := by
  rw [readBytes_advances_exactly h]
  omega


/-- A proof-side encoder used only for round trips, never for signing. -/
def encodeU64LE (x : UInt64) : Bytes :=
  let n := x.toNat
  [n.toUInt8, (n / 256).toUInt8, (n / 65536).toUInt8, (n / 16777216).toUInt8,
   (n / 4294967296).toUInt8, (n / 1099511627776).toUInt8,
   (n / 281474976710656).toUInt8, (n / 72057594037927936).toUInt8]

theorem decode_encode_u64 (x : UInt64) :
    decodeLE (encodeU64LE x) = x.toNat := by
  have bound := x.toNat_lt
  unfold encodeU64LE
  rw [decodeU64LE_correct]
  simp
  omega

end ProofBoy
