import ProofBoy.Programs.Registry
import ProofBoy.Review.Amount

namespace ProofBoy

/-- Position in the message is retained independently of the account indexes. -/
structure ReviewedInstruction where
  index : Nat
  origin : ResolvedInstruction
  effect : Effect

def reviewAt (r : Resolved) (n : Nat) (i : Instruction) : ReviewedInstruction :=
  let origin := bindInstruction r i
  ⟨n, origin, interpret origin⟩

structure TransferView where
  source : String
  destination : String
  rawAmount : String
  displayAmount : String
  selfTransfer : Bool
  deriving DecidableEq, Repr

def solFields (p : Payment) : TransferView :=
  ⟨p.source, p.destination, toString p.amount, solAmount p.amount, p.source == p.destination⟩

def tokenFields (p : TokenPayment) : TransferView :=
  let display := match p.checked with
    | some (_, digits) => decimalAmount p.amount digits
    | none => toString p.amount ++ " raw units"
  ⟨p.source, p.destination, toString p.amount, display, p.source == p.destination⟩

def ReviewedInstruction.solView (i : ReviewedInstruction) : Option TransferView :=
  match i.effect with
  | .sol p => some (solFields p)
  | _ => none

structure Review where
  resolved : Resolved
  selectedSigner : String
  cluster : String

namespace Review

def tx (r : Review) := r.resolved.validated.tx

def signers (r : Review) := r.tx.staticAccounts.take r.tx.header.requiredSignatures

def instructions (r : Review) : List ReviewedInstruction :=
  r.tx.instructions.zipIdx.map fun (i,n) => reviewAt r.resolved n i

def limits (r : Review) : List Nat := r.instructions.filterMap fun i =>
  match i.effect with
  | .limit n => some n
  | _ => none

def prices (r : Review) : List Nat := r.instructions.filterMap fun i =>
  match i.effect with
  | .price n => some n
  | _ => none

def priorityFee (r : Review) : Option Nat :=
  match r.limits, r.prices with
  | [units], [price] => some (priorityBound units price)
  | _, _ => none

private def transferWarnings (p : Payment) : List String :=
  (if p.source = p.destination then ["Self-transfer. Source equals destination."] else []) ++
  (if p.amount = 0 then ["Zero amount requested."] else [])

def warnings (r : Review) : List String :=
  let common := ["Requested actions only. Execution and balances unknown.",
    "Blockhash freshness and network unverified."] ++
    (if r.tx.signatures.isEmpty then [] else ["Signature slots unverified. May include placeholders."]) ++
    (if r.resolved.accounts.any (·.trust == .pinnedDemo) then
      ["Local demo tables only. No chain authentication."] else [])
  let effects := r.instructions.flatMap fun i =>
    match i.effect with
    | .sol p => transferWarnings p
    | .token p => transferWarnings p.toPayment ++
      ["Token accounts are not owner wallets. Owner unknown.",
       if p.checked.isSome then "Decimals from instruction. Checked at execution."
       else "Mint and decimals unknown. Raw units only."]
    | _ => []
  common ++ effects.eraseDups

end Review
end ProofBoy
