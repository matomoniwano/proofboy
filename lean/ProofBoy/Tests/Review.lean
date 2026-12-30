import ProofBoy.Bridge.Response
import ProofBoy.Verification.Positive

namespace ProofBoy.Tests

#guard solAmount 0 == "0 SOL"
#guard solAmount 1 == "0.000000001 SOL"
#guard solAmount 1000 == "0.000001 SOL"
#guard solAmount 100000000 == "0.1 SOL"
#guard solAmount 1000000000 == "1 SOL"
#guard solAmount 1250000000 == "1.25 SOL"
#guard solAmount 18446744073709551615 == "18446744073.709551615 SOL"
#guard decimalAmount 1000000 6 == "1"
#guard decimalAmount 1234567 6 == "1.234567"
#guard decimalAmount 1 9 == "0.000000001"
#guard decimalAmount 500 0 == "500"
#guard decimalAmount 1 255 == "0." ++ String.mk (List.replicate 254 '0') ++ "1"
#guard priorityBound 200001 5 == 2
#guard priorityBound 100000 10 == 1
#guard priorityBound 200001 0 == 0
#guard canApproveDemo demoMessage
#guard !canApproveDemo (demoMessage ++ [0])
#guard !(Bridge.readJson "{\"bad\":1e12345678}").isOk
#guard !(Bridge.readJson "[[[[[]]]]]").isOk
#guard !Bridge.validId "two words"
#guard !Bridge.validId (String.mk (List.replicate 65 'x'))
#guard Bridge.validId "A.0_-z"

end ProofBoy.Tests
