use super::*;
use crate::transport::decode_response;
use serde_json::{json, Value};

fn key(byte: u8) -> String {
    bs58::encode([byte; 32]).into_string()
}

pub(super) fn request() -> Request {
    Request {
        schema_version: 1,
        request_id: "session-4".into(),
        input_type: "message".into(),
        encoding: "hex".into(),
        payload: format!(
            "01000103{}{}{}{}01020200010c020000000100000000000000",
            "01".repeat(32),
            "02".repeat(32),
            "00".repeat(32),
            "08".repeat(32)
        ),
        selected_signer: key(1),
        cluster: "localnet".into(),
        lookup_tables: vec![],
    }
}

fn good() -> Value {
    let req = request();
    let account = |k, signer, writable| {
        json!({
            "key":key(k), "signer":signer, "writable":writable,
            "trust":"staticKey", "table":"", "tableIndex":0
        })
    };
    json!({
        "schemaVersion":1, "requestId":req.request_id, "status":"ok",
        "approvalEligible":true, "policyVersion":1, "cluster":req.cluster,
        "inputType":"message", "version":"legacy", "messageHex":req.payload,
        "messageOffset":0, "consumed":150, "signatureCount":0, "signatureOffsets":[],
        "header":{"requiredSignatures":1,"readonlySigned":0,"readonlyUnsigned":1},
        "selectedSigner":key(1),"feePayer":key(1),"requiredSigners":[key(1)],
        "recentBlockhash":key(8), "staticAccounts":[key(1),key(2),key(0)],
        "accounts":[account(1,true,true),account(2,false,true),account(0,false,false)],
        "lookups":[],"instructionCount":1,
        "instructions":[{
            "index":0, "program":"System Program", "programId":key(0),
            "programIdIndex":2, "accountIndices":[0,1], "start":133, "stop":150,
            "dataHex":"020000000100000000000000", "type":"solTransfer",
            "lamports":"1", "displayAmount":"0.000000001 SOL","selfTransfer":false,
            "source":key(1),"destination":key(2)
        }],
        "priorityFeeLamports":"unknown","warnings":[],"blockers":[]
    })
}

fn decode(reply: Value) -> Result<Response, String> {
    decode_response(&request(), reply.to_string().as_bytes())
}

#[test]
fn exact_response_roundtrip_and_no_elevation() {
    let reply = good();
    assert_eq!(
        serde_json::to_value(decode(reply.clone()).unwrap()).unwrap(),
        reply
    );
    let mut blocked = reply;
    blocked["approvalEligible"] = json!(false);
    assert!(matches!(decode(blocked), Ok(Response::Ok(r)) if !r.approval_eligible));
}

#[test]
fn stale_malformed_and_inconsistent_responses_are_fatal() {
    for (path, forged) in [
        ("/requestId", json!("session-3")),
        ("/cluster", json!("devnet")),
        ("/schemaVersion", json!(2)),
        ("/policyVersion", json!(0)),
        ("/selectedSigner", json!(key(2))),
        ("/messageHex", json!("00")),
        ("/messageOffset", json!(u64::MAX)),
        ("/consumed", json!(u64::MAX)),
        ("/instructions/0/stop", json!(u64::MAX)),
        ("/instructions/0/lamports", json!("01")),
        ("/instructions/0/lamports", json!(1)),
        ("/instructions/0/displayAmount", json!("1e9 SOL")),
        ("/instructions/0/displayAmount", json!("0 SOL")),
        ("/instructions/0/destination", json!(key(3))),
        ("/instructions/0/accountIndices", json!([1, 0])),
        ("/instructions/0/programId", json!(key(42))),
        ("/instructions/0/accountIndices", json!([0, 255])),
        ("/instructions/0/type", json!("unsupported")),
        ("/blockers", json!(["untrusted lookup"])),
        ("/warnings", json!(["\u{1b}[31m"])),
        ("/accounts/1/trust", json!("untrusted")),
        ("/accounts/1/writable", json!(false)),
    ] {
        let mut v = good();
        *v.pointer_mut(path).unwrap() = forged;
        assert!(decode(v).is_err(), "forged {path}");
    }
    let mut v = good();
    v["instructions"][0]["trusted"] = json!(true);
    assert!(decode(v).is_err());
    assert!(decode_response(&request(), b"{}").is_err());
}

#[test]
fn untrusted_request_cannot_select_provenance_or_smuggle_fields() {
    let mut req = serde_json::to_value(request()).unwrap();
    req["lookupTables"] = json!([{"key":key(90),"addresses":[key(3)],"trusted":true}]);
    assert!(read_request(req.to_string().as_bytes()).is_err());
    req["lookupTables"] = json!([]);
    for (name, bad) in [
        ("schemaVersion", json!(2)),
        ("requestId", json!("x/y")),
        ("encoding", json!("guess")),
        ("selectedSigner", json!("111")),
        ("payload", json!("a")),
        ("inputType", json!("unspecified")),
    ] {
        let mut copy = req.clone();
        copy[name] = bad;
        assert!(read_request(copy.to_string().as_bytes()).is_err());
    }
}
