import ProofBoy.Core.Cursor

namespace ProofBoy

/-- Solana's compact-u16 encoding, in least significant group first order. -/
def encodeShortVec (n : Fin 65536) : Bytes :=
  let v := n.val
  if v < 128 then [v.toUInt8]
  else if v < 16384 then [(128 + v % 128).toUInt8, (v / 128).toUInt8]
  else [(128 + v % 128).toUInt8, (128 + v / 128 % 128).toUInt8, (v / 16384).toUInt8]

/-- Result is the decoded length and number of bytes used. Never scans past byte 3. -/
def decodeShortVec : Bytes → Except String (Nat × Nat)
  | [] => .error "UNEXPECTED_END"
  | a :: tail =>
    if a.toNat < 128 then .ok (a.toNat, 1) else
    match tail with
    | [] => .error "UNEXPECTED_END"
    | b :: more =>
      if b.toNat = 0 then .error "NON_CANONICAL_SHORTVEC"
      else if b.toNat < 128 then .ok (a.toNat - 128 + b.toNat * 128, 2)
      else
        match more with
        | [] => .error "UNEXPECTED_END"
        | c :: _ =>
          if c.toNat = 0 then .error "NON_CANONICAL_SHORTVEC"
          else if c.toNat < 4 then
            .ok (a.toNat - 128 + (b.toNat - 128) * 128 + c.toNat * 16384, 3)
          else .error "INTEGER_OVERFLOW"

def readShortVec (field : String := "shortvec") : Parser Nat := do
  let c ← get
  match decodeShortVec (c.input.drop c.offset) with
  | .error code =>
    failAt code field c.offset (if code == "UNEXPECTED_END" then c.remaining + 1 else 0)
      (min 3 c.remaining)
  | .ok (n, used) =>
    let _ ← readBytes used field
    return n

end ProofBoy
