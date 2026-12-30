import ProofBoy.Core.Bytes

namespace ProofBoy

def packetLimit : Nat := 1232

structure ParseError where
  code : String
  field : String
  offset : Nat
  expected : Nat := 0
  actual : Nat := 0
  deriving Repr, BEq

structure Cursor where
  input : Bytes
  offset : Nat
  valid : offset ≤ input.length
  deriving Repr

def Cursor.start (input : Bytes) : Cursor := ⟨input, 0, Nat.zero_le _⟩

def Cursor.remaining (c : Cursor) : Nat := c.input.length - c.offset

abbrev Parser (α : Type) := StateT Cursor (Except ParseError) α

def failAt {α : Type} (code field : String) (offset : Nat)
    (expected actual : Nat := 0) : Parser α :=
  fun _ => .error ⟨code, field, offset, expected, actual⟩

def readBytes (count : Nat) (field : String := "bytes") : Parser Bytes :=
  fun c =>
    if h : c.offset + count ≤ c.input.length then
      .ok (((c.input.drop c.offset).take count), ⟨c.input, c.offset + count, h⟩)
    else
      .error ⟨"UNEXPECTED_END", field, c.offset, count, c.remaining⟩

def readFixed (n : Nat) (field : String) : Parser (FixedBytes n) := do
  let pos := (← get).offset
  let bs ← readBytes n field
  if h : bs.length = n then return ⟨bs, h⟩
  else failAt "INVALID_LENGTH" field pos n bs.length

def readPubkey : Parser Pubkey := readFixed 32 "public key"
def readSignature : Parser Signature := readFixed 64 "signature"
def readBlockhash : Parser Blockhash := readFixed 32 "recent blockhash"

def readU8 (field : String := "u8") : Parser UInt8 := do
  let pos := (← get).offset
  match ← readBytes 1 field with
  | [x] => return x
  | _ => failAt "UNEXPECTED_END" field pos 1 0

def readU16LE : Parser Nat := decodeLE <$> readBytes 2 "u16"
def readU32LE : Parser Nat := decodeLE <$> readBytes 4 "u32"
def readU64LE : Parser Nat := decodeLE <$> readBytes 8 "u64"

private def collect {α : Type} (p : Parser α) : Nat → List α → Parser (List α)
  | 0, acc => pure acc.reverse
  | n+1, acc => do
    let x ← p
    collect p n (x :: acc)

/-- Check a lower bound on the wire cost before traversing any variable-size array.
    Nat arithmetic does not wrap. Every caller supplies a positive minimum width. -/
def readArray {α : Type} (count minWidth : Nat) (field : String)
    (p : Parser α) : Parser (List α) := do
  let c ← get
  if count > packetLimit || minWidth == 0 then
    failAt "RESOURCE_LIMIT_EXCEEDED" field c.offset packetLimit count
  if count * minWidth > c.remaining then
    failAt "UNEXPECTED_END" field c.offset (count * minWidth) c.remaining
  collect p count []

def expectEnd : Parser Unit := do
  let c ← get
  if c.offset ≠ c.input.length then
    failAt "TRAILING_BYTES" "end" c.offset 0 c.remaining

end ProofBoy
