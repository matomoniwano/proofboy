import ProofBoy.Bridge.Response

open ProofBoy.Bridge

private def frame (stream : IO.FS.Stream) : Nat → ByteArray → IO ByteArray
  | 0, acc => pure acc
  | fuel+1, acc => do
    let chunk ← stream.read (min 4096 (maxRequest + 1 - acc.size)).toUSize
    if chunk.size == 0 then return acc
    if acc.size + chunk.size > maxRequest then return acc ++ chunk
    frame stream fuel (acc ++ chunk)

def main : IO Unit := do
  let raw ← frame (← IO.getStdin) (maxRequest + 1) ByteArray.empty
  let fallback := failure "" ⟨"INVALID_REQUEST", "input frame", 0, maxRequest, raw.size⟩
  let response := match String.fromUTF8? raw with
    | some s => if raw.size ≤ maxRequest then respond s else fallback
    | none => fallback
  let out := response.compress
  if out.utf8ByteSize + 1 > maxResponse then
    IO.println (failure "" ⟨"RESOURCE_LIMIT_EXCEEDED", "response", 0, maxResponse, out.utf8ByteSize⟩).compress
  else IO.println out
