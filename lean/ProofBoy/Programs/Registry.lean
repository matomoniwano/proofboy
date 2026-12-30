import ProofBoy.Solana.Types

namespace ProofBoy

def systemId := "11111111111111111111111111111111"
def tokenId := "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA"
def token2022Id := "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"
def computeId := "ComputeBudget111111111111111111111111111111"

def programName (k : String) : String :=
  if k = systemId then "System Program"
  else if k = tokenId then "SPL Token"
  else if k = token2022Id then "Token-2022"
  else if k = computeId then "Compute Budget"
  else "Unknown Program"

structure ResolvedInstruction where
  raw : Instruction
  programId : String
  refs : List Account

/-- Retain the original indexes on failure. A missing key never acquires permissions. -/
def bindInstruction (r : Resolved) (i : Instruction) : ResolvedInstruction :=
  let absent : Account := ⟨"", false, false, .unresolved, "", 0⟩
  ⟨i, r.validated.tx.staticAccounts[i.programIdIndex]?.getD "",
    i.accountIndices.map fun j => r.accounts[j]?.getD absent⟩

structure Payment where
  source : String
  destination : String
  amount : Nat
  deriving DecidableEq, Repr

structure TokenPayment extends Payment where
  authority : String
  checked : Option (String × UInt8)
  deriving DecidableEq, Repr

inductive Effect
  | sol (p : Payment)
  | token (p : TokenPayment)
  | limit (units : Nat)
  | price (microLamports : Nat)
  | unsupported (reason : String)
  deriving DecidableEq, Repr

def Effect.supported : Effect → Bool
  | .unsupported _ => false
  | _ => true

def decodeSystem (i : ResolvedInstruction) : Option Payment :=
  if i.programId = systemId then
    match i.refs, i.raw.data with
    | [s,t], [2,0,0,0,a,b,c,d,e,f,g,h] =>
      if s.signer && s.writable && t.writable then
        some ⟨s.key, t.key, decodeLE [a,b,c,d,e,f,g,h]⟩
      else none
    | _, _ => none
  else none

def decodeToken (i : ResolvedInstruction) : Option TokenPayment :=
  if i.programId = tokenId then
    match i.refs, i.raw.data with
    | [s,t,k], [3,a,b,c,d,e,f,g,h] =>
      if s.writable && t.writable && k.signer then
        some ⟨⟨s.key, t.key, decodeLE [a,b,c,d,e,f,g,h]⟩, k.key, none⟩
      else none
    | [s,m,t,k], [12,a,b,c,d,e,f,g,h,prec] =>
      if s.writable && t.writable && k.signer then
        some ⟨⟨s.key, t.key, decodeLE [a,b,c,d,e,f,g,h]⟩, k.key, some (m.key, prec)⟩
      else none
    | _, _ => none
  else none

private def systemVariant (data : Bytes) : String :=
  if data.length < 4 then "Malformed System instruction" else
  match decodeLE (data.take 4) with
  | 0 => "CreateAccount"
  | 1 => "Assign"
  | 2 => "Transfer with invalid layout or permissions"
  | 3 => "CreateAccountWithSeed"
  | 4 => "AdvanceNonceAccount"
  | 5 => "WithdrawNonceAccount"
  | 6 => "InitializeNonceAccount"
  | 7 => "AuthorizeNonceAccount"
  | 8 => "Allocate"
  | 9 => "AllocateWithSeed"
  | 10 => "AssignWithSeed"
  | 11 => "TransferWithSeed"
  | _ => "Other System instruction"

private def tokenVariant (i : ResolvedInstruction) : String :=
  match i.raw.data.head? with
  | some 3 => if i.refs.length > 3 then "Multisig Transfer" else "Transfer"
  | some 12 => if i.refs.length > 4 then "Multisig TransferChecked" else "TransferChecked"
  | some 4 => "Approve"
  | some 5 => "Revoke"
  | some 6 => "SetAuthority"
  | some 7 => "MintTo"
  | some 8 => "Burn"
  | some 9 => "CloseAccount"
  | _ => "Other token instruction"

def otherEffect (i : ResolvedInstruction) : Effect :=
  if i.programId = computeId then
    match i.refs, i.raw.data with
    | [], [2,a,b,c,d] => .limit (decodeLE [a,b,c,d])
    | [], [3,a,b,c,d,e,f,g,h] => .price (decodeLE [a,b,c,d,e,f,g,h])
    | _, _ => .unsupported "Unsupported or malformed compute budget"
  else if i.programId = systemId then .unsupported ("Unsupported: " ++ systemVariant i.raw.data)
  else if i.programId = token2022Id then
    .unsupported ("Token-2022: " ++ tokenVariant i ++ ". Fees, hooks or extensions unknown.")
  else if i.programId = tokenId then
    .unsupported ("Unsupported or malformed SPL " ++ tokenVariant i)
  else .unsupported "Unknown program. May modify writable accounts."

def interpret (i : ResolvedInstruction) : Effect :=
  if i.refs.any (fun a => a.key == "" || a.trust == .unresolved) then
    .unsupported "Unresolved address"
  else match decodeSystem i with
    | some p => .sol p
    | none => match decodeToken i with
      | some p => .token p
      | none => otherEffect i

end ProofBoy
