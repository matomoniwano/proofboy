import Std

namespace ProofBoy

def splitAmount (n digits : Nat) : Nat × Nat :=
  let scale := 10 ^ digits
  (n / scale, n % scale)

/-- The precision is bounded by one instruction byte. Only trailing zeroes
    in the fractional part are omitted. -/
def decimalAmount (n : Nat) (digits : UInt8) : String :=
  let (whole, frac) := splitAmount n digits.toNat
  if frac = 0 then toString whole else
    let ds := (toString frac).toList
    let pad := List.replicate (digits.toNat - ds.length) '0'
    toString whole ++ "." ++ String.mk (pad ++ (ds.reverse.dropWhile (· == '0')).reverse)

def solAmount (n : Nat) : String := decimalAmount n 9 ++ " SOL"

def priorityBound (limit price : Nat) : Nat := (limit * price + 999999) / 1000000

theorem splitAmount_exact (n digits : Nat) :
    (splitAmount n digits).1 * 10 ^ digits + (splitAmount n digits).2 = n := by
  simp only [splitAmount, Nat.mul_comm (n / _), Nat.div_add_mod]

theorem splitAmount_bounded (n digits : Nat) :
    (splitAmount n digits).2 < 10 ^ digits :=
  Nat.mod_lt _ (Nat.pow_pos (by decide))

theorem priorityBound_rounding (limit price : Nat) :
    limit * price ≤ priorityBound limit price * 1000000 ∧
    priorityBound limit price * 1000000 < limit * price + 1000000 := by
  unfold priorityBound
  omega

end ProofBoy
