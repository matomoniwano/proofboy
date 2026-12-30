import ProofBoy.Review.Policy
import ProofBoy.Solana.Wire

namespace ProofBoy

/-- A complete message with a writable payer, recipient and System Program.
    Encode small keys with 31 leading zero bytes to keep kernel reduction cheap. -/
def demoMessage : Bytes :=
  [1,0,1,3] ++ List.replicate 31 0 ++ [1] ++ List.replicate 31 0 ++ [2] ++
    List.replicate 64 0 ++ [1,2,2,0,1,12,2,0,0,0,1,0,0,0,0,0,0,0]

def canApproveDemo (msg : Bytes) : Bool :=
  match parseMessage msg with
  | .error _ => false
  | .ok v => match resolve v [] with
    | .error _ => false
    | .ok rs => (Review.mk rs "11111111111111111111111111111112" "devnet").eligible

set_option maxRecDepth 4096 in
set_option maxHeartbeats 1500000 in
theorem approval_nonvacuous : canApproveDemo demoMessage = true := by decide +kernel

end ProofBoy
