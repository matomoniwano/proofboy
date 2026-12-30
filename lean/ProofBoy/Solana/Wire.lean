import ProofBoy.Solana.Transaction

namespace ProofBoy

def staticAccount (h : Header) (n : Nat) (key : String) (index : Nat) : Account :=
  let signer := decide (index < h.requiredSignatures)
  let writable := if signer then decide (index < h.requiredSignatures - h.readonlySigned)
    else decide (index < n - h.readonlyUnsigned)
  { key, signer, writable, trust := .staticKey }

def staticPermissions (tx : Transaction) : List Account :=
  tx.staticAccounts.zipIdx.map fun (key, i) =>
    staticAccount tx.header tx.staticAccounts.length key i

private def sample (n : UInt8) : String := base58 (List.replicate 32 n)

/-- Public simulator-only data. Contains no network state or signing material. -/
def demoTables : List Table :=
  [⟨sample 90, [30,31,32,33].map sample⟩,
   ⟨sample 91, [40,41,42,43].map sample⟩]

/-- Host-supplied entries always retain host provenance, even on pin collisions. -/
def getTable (tables : List Table) (key : String) : Option (Table × LookupTrust) :=
  match tables.find? (·.key == key) with
  | some t => some (t, .untrusted)
  | none => (demoTables.find? (·.key == key)).map (·, .pinnedDemo)

structure LoadedRef where
  key : String
  index : Nat
  offset : Nat
  deriving Repr, BEq

def refs (writable : Bool) (lookups : List Lookup) : List LoadedRef :=
  lookups.flatMap fun l =>
    let indices := if writable then l.writableIndices else l.readonlyIndices
    indices.map (fun i => ⟨l.key, i, l.start⟩)

def loadedAccount (tables : List Table) (writable : Bool) (r : LoadedRef) : Account :=
  let (key, trust) := match getTable tables r.key with
    | none => ("", LookupTrust.unresolved)
    | some (table, trust) => (table.addresses[r.index]?.getD "", trust)
  { key, signer := false, writable, trust, table := r.key, tableIndex := r.index }

def resolvedGroup (tables : List Table) (writable : Bool) (lookups : List Lookup) : List Account :=
  (refs writable lookups).map (loadedAccount tables writable)

def assemble (tx : Transaction) (tables : List Table) : List Account :=
  staticPermissions tx ++
    (resolvedGroup tables true tx.lookups ++ resolvedGroup tables false tx.lookups)

/-- Missing tables remain inspectable as explicit unresolved slots. Indices
    outside a known table are invalid and cannot produce an account list. -/
private def lookupError (tx : Transaction) (tables : List Table) : Option ParseError :=
  let requests := refs true tx.lookups ++ refs false tx.lookups
  requests.findSome? fun r => do
    let (table, _) ← getTable tables r.key
    if r.index < table.addresses.length then none
    else some ⟨"INVALID_LOOKUP_INDEX", "lookup", r.offset, table.addresses.length, r.index⟩

def hasDuplicates (accounts : List Account) : Bool :=
  let keys := (accounts.filter (·.trust != .unresolved)).map Account.key
  keys.eraseDups.length != keys.length

def resolve (v : Validated) (tables : List Table) : Except ParseError Resolved :=
  match lookupError v.tx tables with
  | some e => .error e
  | none =>
    let accounts := assemble v.tx tables
    .ok ⟨v, accounts, hasDuplicates accounts⟩

end ProofBoy
