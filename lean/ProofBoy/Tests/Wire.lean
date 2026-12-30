import ProofBoy.Solana.Wire

namespace ProofBoy.Tests.Wire

private def short (b : Bytes) : Option (Nat × Nat) := (decodeShortVec b).toOption

#guard short [0] == some (0, 1)
#guard short [1] == some (1, 1)
#guard short [127] == some (127, 1)
#guard short [128, 1] == some (128, 2)
#guard short [255, 1] == some (255, 2)
#guard short [128, 2] == some (256, 2)
#guard short [255, 127] == some (16383, 2)
#guard short [128, 128, 1] == some (16384, 3)
#guard short [255, 255, 3] == some (65535, 3)
#guard short [128, 0] == none
#guard short [129, 0] == none
#guard short [128] == none
#guard short [255, 255, 4] == none
#guard short [128, 128, 128] == none
#guard short [255, 255, 0] == none
#guard short [128, 128] == none
#guard short [255, 127, 99] == some (16383, 2)
#guard encodeShortVec ⟨65535, by decide⟩ == [255, 255, 3]

private def run {α : Type} (p : Parser α) (input : Bytes) : Option (α × Nat) :=
  (p (Cursor.start input)).toOption.map fun (x, c) => (x, c.offset)

#guard run (readBytes 0) [] == some ([], 0)
#guard run (readBytes 2) [4,5,6] == some ([4,5], 2)
#guard run (readBytes 4) [4,5,6] == none
#guard run (readU8 "byte") [88,99] == some (88, 1)
#guard run readU16LE [1,2] == some (513, 2)
#guard run readU32LE [1,2,3,4] == some (67305985, 4)
#guard run readU64LE (List.replicate 8 255) == some (18446744073709551615, 8)
#guard run (readShortVec "count") [255,255,3,9] == some (65535, 3)
#guard run (readShortVec "count") [128,128,0] == none
#guard run (readArray 65535 1 "bad" (readU8 "item")) [] == none
#guard run (readArray 2 1 "items" (readU8 "item")) [1,2,3] == some ([1,2], 2)

private def key (n : UInt8) : Bytes := List.replicate 32 n
private def b58 (n : UInt8) := base58 (key n)
#guard hex [0,10,15,16,127,128,255] == "000a0f107f80ff"
#guard b58 0 == "11111111111111111111111111111111"
#guard b58 1 == "4vJ9JU1bJJE96FWSJKvHsmmFADCg4gpZQff4P3bkLKi"
#guard validKey (b58 255)
#guard validKey (base58 (List.replicate 31 0 ++ [1]))
#guard !validKey (b58 0 ++ "1")
#guard !validKey "00000000000000000000000000000000"
#guard !validKey "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz"

private def message (program : UInt8 := 2) (dest : UInt8 := 1) : Bytes :=
  [1,0,1,3] ++ key 1 ++ key 2 ++ key 0 ++ key 7 ++
    [1, program, 2, 0, dest, 12, 2,0,0,0, 1,0,0,0,0,0,0,0]

private def envelope (m : Bytes) : Bytes := [1] ++ List.replicate 64 0 ++ m

private def v0 : Bytes :=
  [128] ++ message 2 3 ++ [2] ++ key 90 ++ [2,0,1,1,2] ++ key 91 ++ [1,0,2,1,2]

private def parsed (full : Bool) (b : Bytes) : Option Transaction :=
  (parseInput full b).toOption.map Validated.tx

private def error (full : Bool) (b : Bytes) : String :=
  match parseInput full b with
  | .ok _ => "OK"
  | .error e => e.code

#guard (parsed false (message 2 1)).map Transaction.rawMessage == some (message 2 1)
#guard (parsed true (envelope (message 2 1))).map Transaction.messageOffset == some 65
#guard (parsed true (envelope (message 2 1))).map Transaction.rawMessage == some (message 2 1)
#guard (parsed true (envelope v0)).map Transaction.rawMessage == some v0
#guard (parsed false v0).map Transaction.version == some "v0"
#guard (parsed false ([128] ++ message 2 1 ++ [0])).isSome
#guard (parsed false (message 2 0)).isSome
#guard (parsed true (envelope (message 2 1))).map (fun tx =>
  tx.instructions.map fun i => (i.start, i.stop)) == some [(198, 215)]

#guard error false [] == "UNEXPECTED_END"
#guard error true [] == "UNEXPECTED_END"
#guard error true [0] == "INVALID_SIGNATURE_COUNT"
#guard error true [1,2,3] == "UNEXPECTED_END"
#guard error true [129] == "UNSUPPORTED_VERSION"
#guard error false [129] == "UNSUPPORTED_VERSION"
#guard error false [255] == "UNSUPPORTED_VERSION"
#guard error false (message 0 1) == "INVALID_PROGRAM_INDEX"
#guard error false (message 3 1) == "INVALID_PROGRAM_INDEX"
#guard error false (message 2 3) == "INVALID_ACCOUNT_INDEX"
#guard error false (message 2 1 ++ [0]) == "TRAILING_BYTES"
#guard error false ((message 2 1).drop 1) != "OK"
#guard error false ([1,1,1] ++ (message 2 1).drop 3) == "INVALID_HEADER"
#guard error false ([1,0,3] ++ (message 2 1).drop 3) == "INVALID_HEADER"
#guard error false ([0,0,1] ++ (message 2 1).drop 3) == "INVALID_HEADER"
#guard error false [1,0,1,255,255,3] == "RESOURCE_LIMIT_EXCEEDED"
#guard error false [1,0,1,128,0] == "NON_CANONICAL_SHORTVEC"
#guard error false [1,0,1,255,255,4] == "INTEGER_OVERFLOW"
#guard error false ([128] ++ message 2 1 ++ [1] ++ key 90 ++ [0,0]) == "INVALID_LENGTH"
#guard error false ([128] ++ message 3 1 ++ [1] ++ key 90 ++ [1,0,0]) == "INVALID_PROGRAM_INDEX"
#guard error false (List.replicate 1233 0) == "TRANSACTION_TOO_LARGE"
#guard error true ([2] ++ List.replicate 128 0 ++ message 2 1) == "INVALID_SIGNATURE_COUNT"

private def withData (n : Fin 65536) :=
  (message 2 1).take 137 ++ encodeShortVec n ++ List.replicate n.val 0

-- 137 initial bytes + two length bytes + 1028 data bytes + 65 implied envelope bytes.
#guard error false (withData ⟨1028, by decide⟩) == "OK"
#guard error false (withData ⟨1029, by decide⟩) == "TRANSACTION_TOO_LARGE"
#guard error true (envelope (withData ⟨1028, by decide⟩)) == "OK"
#guard error true (envelope (withData ⟨1029, by decide⟩)) == "TRANSACTION_TOO_LARGE"

private def loaded (b : Bytes) (tables : List Table) : Option Resolved := do
  let v ← (parseMessage b).toOption
  (resolve v tables).toOption

#guard (loaded v0 []).map (fun r => r.accounts.map Account.key) ==
  some ([1,2,0,30,31,40,32,41,42].map b58)
#guard (loaded v0 []).map (fun r => r.accounts.map Account.signer) ==
  some (true :: List.replicate 8 false)
#guard (loaded v0 []).map (fun r => r.accounts.map Account.writable) ==
  some [true,true,false,true,true,true,false,false,false]
#guard (loaded v0 [⟨b58 90, [b58 30]⟩]).isNone
#guard (loaded v0 demoTables).map (fun r =>
  (r.accounts.drop 3).all (·.trust == .untrusted)) == some true
#guard (loaded v0 []).map (fun r =>
  (r.accounts.drop 3).all (·.trust == .pinnedDemo)) == some true
#guard (loaded v0 [⟨b58 90, [b58 1, b58 2, b58 3]⟩]).map Resolved.duplicates == some true
#guard (loaded (message 2 0) []).map Resolved.duplicates == some false
#guard (loaded ([128] ++ message 2 3 ++ [1] ++ key 99 ++ [1,1,0]) []).map (fun r =>
  (r.accounts.drop 3).map Account.trust) == some [.unresolved]
#guard error false ([128] ++ message 2 1 ++ [1] ++ key 90 ++ [254,1] ++
  List.replicate 254 0 ++ [0]) == "RESOURCE_LIMIT_EXCEEDED"

end ProofBoy.Tests.Wire
