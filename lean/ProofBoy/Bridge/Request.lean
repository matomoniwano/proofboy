import Lean.Data.Json.Parser
import Lean.Data.Json.FromToJson
import ProofBoy.Solana.Wire

namespace ProofBoy.Bridge
open Lean

structure Request where
  id : String
  inputType : String
  signer : String
  cluster : String
  tables : List Table
  payload : String

def maxRequest := 65536
def maxResponse := 1048576

private structure Scan where
  quoted : Bool := false
  depth : Nat := 0
  fields : Nat := 0
  digits : Nat := 0
  valid : Bool := true

/-- Bound the standard JSON parser before it sees nested containers or
    numeric exponents. The canonical bridge uses unescaped ASCII strings
    and only one JSON number, the one-digit schema version. -/
private def scan (s : Scan) (c : Char) : Scan :=
  if c = '"' then { s with quoted := !s.quoted }
  else if s.quoted then { s with valid := s.valid && c != '\\' && c.toNat < 128 }
  else if c = '[' || c = '{' then
    { s with depth := s.depth + 1, valid := s.valid && s.depth < 4 }
  else if c = ']' || c = '}' then
    { s with depth := s.depth - 1, valid := s.valid && s.depth > 0 }
  else if c = ':' then { s with fields := s.fields + 1 }
  else if c.isDigit then { s with digits := s.digits + 1 }
  else { s with valid := s.valid && (c = ',' || c.isWhitespace) }

def readJson (input : String) : Except String (Json × Nat) := do
  if input.utf8ByteSize > maxRequest then throw "request length"
  let s := input.foldl scan {}
  unless s.valid && s.digits ≤ 1 && s.fields ≤ 72 do throw "JSON profile"
  let j ← (Json.parse input).mapError fun _ => "JSON syntax"
  return (j, s.fields)

def validId (id : String) : Bool :=
  id.length > 0 && id.length ≤ 64 &&
    id.toList.all fun c => c.isAlphanum || c = '.' || c = '-' || c = '_'

def requestId (j : Json) : String :=
  let id := (j.getObjValAs? String "requestId").toOption.getD ""
  if validId id then id else ""

private def field (α : Type) [FromJson α] (j : Json) (k : String) : Except String α :=
  (j.getObjValAs? α k).mapError fun _ => k

private def readTable (j : Json) : Except String Table := do
  let key ← field String j "key"
  let addresses ← field (List String) j "addresses"
  unless validKey key && addresses.length ≤ 256 && addresses.all validKey do
    throw "lookupTables"
  return ⟨key, addresses⟩

def readRequest (j : Json) (fields : Nat) : Except String Request := do
  if (← field Nat j "schemaVersion") != 1 then throw "schemaVersion"
  let id := requestId j
  if id.isEmpty then throw "requestId"
  let kind ← field String j "inputType"
  unless kind = "transaction" || kind = "message" do throw "inputType"
  unless (← field String j "encoding") = "hex" do throw "encoding"
  let payload ← field String j "payload"
  let signer ← field String j "selectedSigner"
  unless validKey signer do throw "selectedSigner"
  let cluster ← field String j "cluster"
  unless ["devnet", "testnet", "localnet", "mainnet-beta"].contains cluster do throw "cluster"
  let ts ← field (Array Json) j "lookupTables"
  -- Every required field has been read explicitly. Extra separators catch
  -- unknown or duplicate fields even if Json.parse merged duplicate keys.
  if ts.size > 32 || fields != 8 + 2 * ts.size then throw "field count"
  let tables ← ts.toList.mapM readTable
  if (tables.map Table.key).eraseDups.length != tables.length then throw "duplicate table"
  return ⟨id, kind, signer, cluster, tables, payload⟩

private def nibble (c : Char) : Option Nat :=
  if c.isDigit then some (c.toNat - 48)
  else if c ≥ 'A' && c ≤ 'F' then some (c.toNat - 55)
  else if c ≥ 'a' && c ≤ 'f' then some (c.toNat - 87)
  else none

private def unhex : List Char → Bytes → Option Bytes
  | [], acc => some acc.reverse
  | a :: b :: rest, acc => do
    let n := (← nibble a) * 16 + (← nibble b)
    unhex rest (n.toUInt8 :: acc)
  | _, _ => none

def parsePayload (req : Request) : Except ParseError Resolved := do
  if req.payload.length > packetLimit * 2 then
    throw ⟨"TRANSACTION_TOO_LARGE", "payload", 0, packetLimit, (req.payload.length + 1) / 2⟩
  let some bs := unhex req.payload.toList [] |
    throw ⟨"INVALID_HEX", "payload", 0, 0, req.payload.length⟩
  let v ← if req.inputType = "transaction" then parseTransaction bs else parseMessage bs
  resolve v req.tables

end ProofBoy.Bridge
