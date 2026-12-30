import ProofBoy.Solana.Types

namespace ProofBoy

private def readIndices (field : String) : Parser (List Nat) := do
  let count ← readShortVec field
  return (← readBytes count field).map UInt8.toNat

private def readInstruction : Parser Instruction := do
  let start := (← get).offset
  let programIdIndex := (← readU8 "program index").toNat
  let accountIndices ← readIndices "account indices"
  let n ← readShortVec "instruction data length"
  let data ← readBytes n "instruction data"
  return ⟨programIdIndex, accountIndices, data, start, (← get).offset⟩

private def readLookup : Parser Lookup := do
  let start := (← get).offset
  let key := base58 (← readPubkey).bytes
  let writableIndices ← readIndices "writable indices"
  let readonlyIndices ← readIndices "readonly indices"
  if writableIndices.isEmpty && readonlyIndices.isEmpty then
    failAt "INVALID_LENGTH" "empty lookup" start 1 0
  return ⟨key, writableIndices, readonlyIndices, start⟩

private def readEnvelope : Parser (List Bytes) := do
  let c ← get
  -- A valid packet cannot have 129 signatures or use the v1 envelope.
  if c.input.head? == some 0x81 then
    failAt "UNSUPPORTED_VERSION" "transaction envelope" 0 0 129
  let n ← readShortVec "signature count"
  if n == 0 || n > packetLimit / 64 then
    failAt "INVALID_SIGNATURE_COUNT" "signature count" 0 (packetLimit / 64) n
  return (← readArray n 64 "signatures" readSignature).map FixedBytes.bytes

/-- Parse the message after the optional signature envelope. Preserve its start
    and the exact original bytes. No reserialization participates in review. -/
def readTransaction (full : Bool) : Parser Transaction := do
  let sigs ← if full then readEnvelope else pure []
  let cursor ← get
  let first := (← readU8 "version or header").toNat
  if first > 128 then
    failAt "UNSUPPORTED_VERSION" "message version" cursor.offset 128 first
  let version := if first == 128 then "v0" else "legacy"
  let required ← if first == 128 then UInt8.toNat <$> readU8 "required signatures" else pure first
  let signed := (← readU8 "readonly signed").toNat
  let unsigned := (← readU8 "readonly unsigned").toNat
  let n ← readShortVec "static account count"
  let keys ← readArray n 32 "static accounts" readPubkey
  let hash ← readBlockhash
  let count ← readShortVec "instruction count"
  let instructions ← readArray count 3 "instructions" readInstruction
  let lookups ← if first == 128 then do
      let tables ← readShortVec "lookup count"
      readArray tables 34 "lookups" readLookup
    else pure []
  expectEnd
  return {
    original := cursor.input, rawMessage := cursor.input.drop cursor.offset
    messageOffset := cursor.offset, consumed := (← get).offset
    signatures := sigs, version, header := ⟨required, signed, unsigned⟩
    staticAccounts := keys.map (fun k => base58 k.bytes)
    recentBlockhash := base58 hash.bytes, instructions, lookups
  }

private def badProgram (t : Transaction) : ParseError :=
  match t.instructions.find? (fun i => !(programValid t i)) with
  | none => ⟨"INVALID_PROGRAM_INDEX", "program", t.messageOffset, 0, 0⟩
  | some i => ⟨"INVALID_PROGRAM_INDEX", "program", i.start,
    t.staticAccounts.length - 1, i.programIdIndex⟩

private def badAccount (t : Transaction) : ParseError :=
  match t.instructions.find? (fun i => !(accountsValid t i)) with
  | none => ⟨"INVALID_ACCOUNT_INDEX", "instruction", t.messageOffset, 0, 0⟩
  | some i =>
    let j := (i.accountIndices.find? (· >= t.accountCount)).getD 0
    ⟨"INVALID_ACCOUNT_INDEX", "instruction", i.start, t.accountCount - 1, j⟩

def validate (t : Transaction) : Except ParseError Validated :=
  if h : headerValid t = true then
    if s : t.signatures.length = t.header.requiredSignatures ∨ t.messageOffset = 0 then
      if z : t.rawMessage.length + 1 + 64 * t.header.requiredSignatures ≤ packetLimit then
        if c : t.accountCount ≤ 256 then
          if p : t.instructions.all (programValid t) = true then
            if a : t.instructions.all (accountsValid t) = true then
              .ok ⟨t, h, p, a, c, s, z⟩
            else .error (badAccount t)
          else .error (badProgram t)
        else .error ⟨"RESOURCE_LIMIT_EXCEEDED", "account count", t.messageOffset, 256, t.accountCount⟩
      else .error ⟨"TRANSACTION_TOO_LARGE", "implied transaction", t.messageOffset,
        packetLimit, t.rawMessage.length + 1 + 64 * t.header.requiredSignatures⟩
    else .error ⟨"INVALID_SIGNATURE_COUNT", "signatures", 0,
      t.header.requiredSignatures, t.signatures.length⟩
  else .error ⟨"INVALID_HEADER", "message header", t.messageOffset, t.staticAccounts.length,
    t.header.requiredSignatures + t.header.readonlyUnsigned⟩

/-- Independently check framing at the public boundary. Given the packet bound,
    a supported signature count always has a single-byte encoding. -/
def parseInput (full : Bool) (input : Bytes) : Except ParseError Validated :=
  if input.length > packetLimit then
    .error ⟨"TRANSACTION_TOO_LARGE", "input", 0, packetLimit, input.length⟩
  else
    match readTransaction full (Cursor.start input) with
    | .error e => .error e
    | .ok (tx, final) =>
      if final.offset = input.length ∧ tx.consumed = final.offset ∧ tx.original = input ∧
          tx.messageOffset = (if full then 1 + 64 * tx.signatures.length else 0) ∧
          tx.rawMessage = input.drop tx.messageOffset then
        validate tx
      else .error ⟨"INVALID_LENGTH", "framing", final.offset, input.length, tx.consumed⟩

def parseTransaction : Bytes → Except ParseError Validated := parseInput true
def parseMessage : Bytes → Except ParseError Validated := parseInput false

end ProofBoy
