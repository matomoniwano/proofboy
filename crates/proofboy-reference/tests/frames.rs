//! Exercise the Lean executable directly. Rust validation must not be the only
//! line of defense against malformed frames.
use proofboy_reference::sdk::{envelope, key, legacy};
use serde_json::{json, Value};
use solana_system_interface::instruction::transfer;
use std::{
    io::Write,
    path::Path,
    process::{Command, Stdio},
};

fn frame(bytes: &[u8]) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../lean/.lake/build/bin")
        .join(format!("proofboy{}", std::env::consts::EXE_SUFFIX));
    let mut child = Command::new(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Build the Lean core with lake build first");
    child.stdin.take().unwrap().write_all(bytes).unwrap();
    let reply = child.wait_with_output().unwrap();
    assert!(reply.status.success(), "{:?}", reply.status);
    assert!(reply.stdout.len() <= proofboy_bridge::RESPONSE_LIMIT);
    serde_json::from_slice(&reply.stdout).expect("one machine-readable response")
}

fn demo() -> Value {
    envelope("direct", legacy(key(1), &[transfer(&key(1), &key(2), 1)]))
}

fn reject(bytes: &[u8], code: &str) {
    let response = frame(bytes);
    assert_eq!(response["status"], "error", "{response}");
    assert_eq!(response["error"]["code"], code, "{response}");
    assert_eq!(response["approvalEligible"], false);
}

#[test]
fn schema_ids_and_required_fields() {
    let good = demo();
    for field in good.as_object().unwrap().keys() {
        let mut broken = good.clone();
        broken.as_object_mut().unwrap().remove(field);
        reject(broken.to_string().as_bytes(), "INVALID_REQUEST");
    }
    for (field, bad) in [
        ("schemaVersion", json!(2)),
        ("requestId", json!("")),
        ("requestId", json!("unsafe id")),
        ("requestId", json!("x".repeat(65))),
        ("inputType", json!("guess")),
        ("encoding", json!("base64")),
        ("selectedSigner", json!("not-a-key")),
        ("cluster", json!("unknown")),
        ("summary", json!("Host-provided message")),
    ] {
        let mut broken = good.clone();
        broken[field] = bad;
        reject(broken.to_string().as_bytes(), "INVALID_REQUEST");
    }
}

#[test]
fn invalid_json_utf8_duplicate_keys_and_frame_cap() {
    let good = demo().to_string();
    let duplicate = good.replacen('{', "{\"requestId\":\"old\",", 1);
    for bad in [
        b"".as_slice(),
        b"[]",
        b"{",
        &[0xff, 0xfe],
        b"[[[[[1]]]]]",
        b"{\"schemaVersion\":1e800000000}",
        duplicate.as_bytes(),
    ] {
        reject(bad, "INVALID_REQUEST");
    }
    let mut boundary = good.into_bytes();
    boundary.resize(proofboy_bridge::REQUEST_LIMIT, b' ');
    assert_eq!(frame(&boundary)["approvalEligible"], true);
    boundary.push(b' ');
    reject(&boundary, "INVALID_REQUEST");
}

#[test]
fn malformed_hex_oversized_packet_and_host_trust() {
    for (payload, code) in [
        ("f".to_owned(), "INVALID_HEX"),
        ("gg".to_owned(), "INVALID_HEX"),
        ("00".repeat(1233), "TRANSACTION_TOO_LARGE"),
    ] {
        let mut broken = demo();
        broken["payload"] = json!(payload);
        reject(broken.to_string().as_bytes(), code);
    }
    let mut req = demo();
    let table = json!({"key": key(90).to_string(), "addresses": [key(1).to_string()]});
    req["lookupTables"] = json!([table, table]);
    reject(req.to_string().as_bytes(), "INVALID_REQUEST");
    req["lookupTables"] = json!([table]);
    req["lookupTables"][0]["trusted"] = json!(true);
    reject(req.to_string().as_bytes(), "INVALID_REQUEST");
}
