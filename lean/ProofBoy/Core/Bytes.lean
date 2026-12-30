import Std

namespace ProofBoy

abbrev Bytes := List UInt8

/-- A fixed-width wire field checked at the parsing boundary. -/
structure FixedBytes (size : Nat) where
  bytes : Bytes
  size_eq : bytes.length = size

abbrev Pubkey := FixedBytes 32
abbrev Signature := FixedBytes 64
abbrev Blockhash := FixedBytes 32

private def digit (n : Nat) : Char :=
  Char.ofNat (if n < 10 then 48 + n else 87 + n)

def hex (b : Bytes) : String :=
  String.mk (b.flatMap fun x => [digit (x.toNat / 16), digit (x.toNat % 16)])

private def alphabet : List Char :=
  "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz".toList

/-- At most two base-58 digits per nonzero input byte since 58² > 256. -/
private def encode58 : Nat → Nat → List Char → List Char
  | 0, _, acc => acc
  | n+1, x, acc =>
    if x = 0 then acc else
      encode58 n (x / 58) ((alphabet[x % 58]?.getD '?') :: acc)

def base58 (b : Bytes) : String :=
  let zeros := (b.takeWhile (· == 0)).length
  let num := b.foldl (fun n x => n * 256 + x.toNat) 0
  String.mk (List.replicate zeros '1' ++ encode58 (2 * b.length) num [])

/-- Leading '1's encode zero bytes. Check exact decoded length, including those bytes. -/
def validKey (s : String) : Bool := Id.run do
  if s.length < 32 || s.length > 44 then return false
  let zeros := (s.toList.takeWhile (· == '1')).length
  if zeros > 32 then return false
  let mut n := 0
  for c in s.toList do
    let d := alphabet.idxOf c
    if d >= 58 then return false
    n := n * 58 + d
  let width := 32 - zeros
  return if width == 0 then n == 0
    else 256 ^ (width - 1) ≤ n && n < 256 ^ width

/-- Horner evaluation from most significant to least significant byte. -/
def decodeLE (b : Bytes) : Nat :=
  b.foldr (fun x n => x.toNat + n * 256) 0

end ProofBoy
