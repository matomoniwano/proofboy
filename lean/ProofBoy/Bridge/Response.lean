import ProofBoy.Bridge.Request
import ProofBoy.Review.Policy

namespace ProofBoy.Bridge
open Lean

def failure (id : String) (e : ParseError) : Json :=
  Json.mkObj [
    ("schemaVersion", toJson 1), ("requestId", toJson id), ("status", toJson "error"),
    ("approvalEligible", toJson false),
    ("error", Json.mkObj [("code", toJson e.code), ("field", toJson e.field),
      ("message", toJson s!"{e.code} in {e.field} at byte {e.offset}"),
      ("offset", toJson e.offset), ("expected", toJson e.expected), ("actual", toJson e.actual)])]

def accountJson (a : Account) : Json := Json.mkObj [
  ("key", toJson a.key), ("signer", toJson a.signer), ("writable", toJson a.writable),
  ("trust", toJson a.trust.label), ("table", toJson a.table), ("tableIndex", toJson a.tableIndex)]

def lookupJson (l : Lookup) : Json := Json.mkObj [
  ("key", toJson l.key), ("writableIndices", toJson l.writableIndices),
  ("readonlyIndices", toJson l.readonlyIndices)]

private def transferEntries (v : TransferView) (raw : String) : List (String × Json) :=
  [("source", toJson v.source), ("destination", toJson v.destination),
   ("displayAmount", toJson v.displayAmount), (raw, toJson v.rawAmount),
   ("selfTransfer", toJson v.selfTransfer)]

def effectEntries : Effect → List (String × Json)
  | .sol p => ("type", toJson "solTransfer") :: transferEntries (solFields p) "lamports"
  | .token p =>
    let body := ("authority", toJson p.authority) :: transferEntries (tokenFields p) "amount"
    match p.checked with
    | none => ("type", toJson "tokenTransfer") :: body
    | some (mint, prec) => [("type", toJson "tokenTransferChecked"), ("mint", toJson mint),
                            ("decimals", toJson prec.toNat)] ++ body
  | .limit n => [("type", toJson "computeUnitLimit"), ("units", toJson n)]
  | .price n => [("type", toJson "computeUnitPrice"), ("microLamports", toJson (toString n))]
  | .unsupported reason => [("type", toJson "unsupported"), ("reason", toJson reason)]

def instructionJson (i : ReviewedInstruction) : Json :=
  let raw := i.origin.raw
  Json.mkObj ([
    ("index", toJson i.index), ("programId", toJson i.origin.programId),
    ("program", toJson (programName i.origin.programId)),
    ("programIdIndex", toJson raw.programIdIndex), ("accountIndices", toJson raw.accountIndices),
    ("start", toJson raw.start), ("stop", toJson raw.stop), ("dataHex", toJson (hex raw.data))] ++
    effectEntries i.effect)

def success (req : Request) (r : Review) : Json :=
  let tx := r.tx
  let h := tx.header
  Json.mkObj [
    ("schemaVersion", toJson 1), ("requestId", toJson req.id), ("status", toJson "ok"),
    ("policyVersion", toJson policyVersion), ("inputType", toJson req.inputType),
    ("cluster", toJson r.cluster), ("selectedSigner", toJson r.selectedSigner),
    ("version", toJson tx.version), ("feePayer", toJson (tx.staticAccounts.head?.getD "")),
    ("requiredSigners", toJson r.signers), ("recentBlockhash", toJson tx.recentBlockhash),
    ("messageHex", toJson (hex tx.rawMessage)), ("messageOffset", toJson tx.messageOffset),
    ("consumed", toJson tx.consumed), ("signatureCount", toJson tx.signatures.length),
    ("signatureOffsets", toJson ((List.range tx.signatures.length).map fun i => 1 + 64 * i)),
    ("header", Json.mkObj [("requiredSignatures", toJson h.requiredSignatures),
      ("readonlySigned", toJson h.readonlySigned), ("readonlyUnsigned", toJson h.readonlyUnsigned)]),
    ("staticAccounts", toJson tx.staticAccounts), ("accounts", toJson (r.resolved.accounts.map accountJson)),
    ("lookups", toJson (tx.lookups.map lookupJson)), ("instructionCount", toJson r.instructions.length),
    ("instructions", toJson (r.instructions.map instructionJson)), ("warnings", toJson r.warnings),
    ("priorityFeeLamports", toJson ((r.priorityFee.map toString).getD "unknown")),
    ("blockers", toJson r.blockers), ("approvalEligible", toJson r.eligible)]

def respond (raw : String) : Json :=
  match readJson raw with
  | .error msg => failure "" ⟨"INVALID_REQUEST", msg, 0, 0, 0⟩
  | .ok (j, fields) =>
    match readRequest j fields with
    | .error msg => failure (requestId j) ⟨"INVALID_REQUEST", msg, 0, 0, 0⟩
    | .ok req =>
      match parsePayload req with
      | .error e => failure req.id e
      | .ok rs => success req ⟨rs, req.signer, req.cluster⟩

end ProofBoy.Bridge
