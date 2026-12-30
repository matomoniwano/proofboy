import ProofBoy.Core.ShortVec

namespace ProofBoy

structure Header where
  requiredSignatures : Nat
  readonlySigned : Nat
  readonlyUnsigned : Nat
  deriving Repr, BEq

structure Instruction where
  programIdIndex : Nat
  accountIndices : List Nat
  data : Bytes
  start : Nat
  stop : Nat
  deriving Repr, BEq

structure Lookup where
  key : String
  writableIndices : List Nat
  readonlyIndices : List Nat
  start : Nat
  deriving Repr, BEq

/-- All byte ranges are zero-based and half-open, relative to the selected input. -/
structure Transaction where
  original : Bytes
  rawMessage : Bytes
  messageOffset : Nat
  consumed : Nat
  signatures : List Bytes
  version : String
  header : Header
  staticAccounts : List String
  recentBlockhash : String
  instructions : List Instruction
  lookups : List Lookup
  deriving Repr

def Transaction.accountCount (t : Transaction) : Nat :=
  t.staticAccounts.length +
    (t.lookups.map fun l => l.writableIndices.length + l.readonlyIndices.length).sum

def headerValid (t : Transaction) : Bool :=
  let h := t.header
  h.requiredSignatures > 0 && h.readonlySigned < h.requiredSignatures &&
    h.requiredSignatures + h.readonlyUnsigned ≤ t.staticAccounts.length

def programValid (t : Transaction) (i : Instruction) : Bool :=
  i.programIdIndex > 0 && i.programIdIndex < t.staticAccounts.length

def accountsValid (t : Transaction) (i : Instruction) : Bool :=
  i.accountIndices.all (fun j => j < t.accountCount)

/-- Structural checks are prerequisites of resolution. The network may impose
    additional restrictions, e.g. a lower account-lock limit. -/
structure Validated where
  tx : Transaction
  headerOK : headerValid tx = true
  programsOK : tx.instructions.all (programValid tx) = true
  accountsOK : tx.instructions.all (accountsValid tx) = true
  countOK : tx.accountCount ≤ 256
  signaturesOK : tx.signatures.length = tx.header.requiredSignatures ∨ tx.messageOffset = 0
  sizeOK : tx.rawMessage.length + 1 + 64 * tx.header.requiredSignatures ≤ packetLimit
  deriving Repr

inductive LookupTrust
  | staticKey | pinnedDemo | untrusted | unresolved
  deriving Repr, BEq, DecidableEq

def LookupTrust.label : LookupTrust → String
  | .staticKey => "staticKey"
  | .pinnedDemo => "pinnedDemo"
  | .untrusted => "untrusted"
  | .unresolved => "unresolved"

structure Account where
  key : String
  signer : Bool
  writable : Bool
  trust : LookupTrust
  table : String := ""
  tableIndex : Nat := 0
  deriving Repr, BEq, DecidableEq

structure Table where
  key : String
  addresses : List String
  deriving Repr, BEq

structure Resolved where
  validated : Validated
  accounts : List Account
  duplicates : Bool
  deriving Repr

end ProofBoy
