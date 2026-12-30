//! Run after `lake build` in lean/. Each review crosses the real subprocess boundary.
mod common;
use common::{check_supported, lean};
use proofboy_reference::{
    corpus,
    sdk::{checked, envelope, key, legacy, tables, versioned},
    Outcome::*,
};
use serde_json::json;
use solana_compute_budget_interface::ComputeBudgetInstruction as Budget;
use solana_instruction::{AccountMeta, Instruction};
use solana_message::VersionedMessage;
use solana_short_vec::{decode_shortu16_len, ShortU16};
use solana_system_interface::instruction::transfer;
use spl_token_interface::instruction::{self as token, TokenInstruction};
use std::{collections::HashSet, fs};

#[test]
fn committed_corpus_matches_the_sdk_generator() {
    let mut names = HashSet::new();
    for case in corpus() {
        assert!(names.insert(case.name), "ambiguous fixture {}", case.name);
        let disk = fs::read_to_string(case.path()).unwrap();
        assert_eq!(disk.replace("\r\n", "\n"), case.render(), "{}", case.name);
    }
}

#[test]
fn sdk_shortvec_vectors_and_full_domain() {
    for n in 0..=u16::MAX {
        let bytes = bincode::serialize(&ShortU16(n)).unwrap();
        assert_eq!(decode_shortu16_len(&bytes), Ok((n as usize, bytes.len())));
    }
    // Same canonical vectors as the Lean unit suite, evaluated by the pinned SDK.
    for (n, text) in [
        (0, "00"),
        (1, "01"),
        (127, "7f"),
        (128, "8001"),
        (255, "ff01"),
        (256, "8002"),
        (16383, "ff7f"),
        (16384, "808001"),
        (65535, "ffff03"),
    ] {
        assert_eq!(hex::encode(bincode::serialize(&ShortU16(n)).unwrap()), text);
    }
    for text in ["8000", "8100", "80", "ffff04", "808080"] {
        assert!(decode_shortu16_len(&hex::decode(text).unwrap()).is_err());
    }
}

#[test]
fn supported_fields_match_sdk_decoding() {
    for case in corpus().into_iter().filter(|c| c.expected == Eligible) {
        eprintln!("Comparing {}", case.name);
        let review = lean(&case.request);
        check_supported(&case.request, &review);
    }
}

#[test]
fn malformed_wire_returns_specific_errors() {
    for case in corpus().into_iter().filter(|c| c.expected == Invalid) {
        let expected = match case.name {
            "truncated-signature"
            | "empty"
            | "truncated-key"
            | "truncated-blockhash"
            | "truncated-shortvec" => "UNEXPECTED_END",
            "unsupported-version" | "unsupported-v1-envelope" => "UNSUPPORTED_VERSION",
            "overflow-shortvec" | "overlong-shortvec" => "INTEGER_OVERFLOW",
            "alias-shortvec" => "NON_CANONICAL_SHORTVEC",
            "invalid-header" | "invalid-unsigned-header" => "INVALID_HEADER",
            "invalid-signature-count" => "INVALID_SIGNATURE_COUNT",
            "invalid-program-index" | "payer-as-program" | "loaded-program" => {
                "INVALID_PROGRAM_INDEX"
            }
            "invalid-account-index" => "INVALID_ACCOUNT_INDEX",
            "invalid-lookup-index" => "INVALID_LOOKUP_INDEX",
            "empty-lookup" => "INVALID_LENGTH",
            "trailing-bytes" => "TRAILING_BYTES",
            "oversized-implied-envelope" => "TRANSACTION_TOO_LARGE",
            "excessive-account-space" | "excessive-vector-length" => "RESOURCE_LIMIT_EXCEEDED",
            other => panic!("Missing expected error for {other}"),
        };
        let result = lean(&case.request);
        assert_eq!(result["status"], "error", "{}", case.name);
        assert_eq!(result["error"]["code"], expected, "{}: {result}", case.name);
        assert_eq!(result["approvalEligible"], false);
    }
}

#[test]
fn inspectable_blockers_cannot_approve() {
    for case in corpus().into_iter().filter(|c| c.expected == Blocked) {
        eprintln!("Testing blocked review {}", case.name);
        let review = lean(&case.request);
        assert_eq!(review["status"], "ok");
        assert_eq!(review["approvalEligible"], false);
        assert!(!review["blockers"].as_array().unwrap().is_empty());
        let ix = &review["instructions"];
        match case.name {
            "malicious-hidden-instruction" | "hidden-authority-change" => {
                assert_eq!(review["instructionCount"], 2);
                assert_eq!(ix[0]["type"], "solTransfer");
                assert_eq!(ix[1]["type"], "unsupported");
                if case.name == "malicious-hidden-instruction" {
                    assert_eq!(ix[1]["programId"], key(99).to_string());
                    assert_eq!(ix[1]["dataHex"], "020000004d00000000000000");
                    assert_eq!(ix[1]["accountIndices"], json!([0, 2]));
                } else {
                    assert!(ix[1]["reason"].as_str().unwrap().contains("SetAuthority"));
                }
            }
            "lookup-substitution" => {
                assert_eq!(review["accounts"][2]["trust"], "untrusted");
                assert_eq!(review["accounts"][2]["key"], key(99).to_string());
            }
            "unresolved-lookup" => {
                assert_eq!(review["accounts"][2]["trust"], "unresolved");
                assert_eq!(review["accounts"][2]["key"], "");
                assert_eq!(ix[0]["type"], "unsupported");
            }
            "token-2022" => {
                assert_eq!(ix[0]["program"], "Token-2022");
                assert_eq!(ix[0]["type"], "unsupported");
            }
            "empty-instruction-list" => assert_eq!(ix, &json!([])),
            "different-signer" | "duplicate-key" | "duplicate-budget" => {
                // The instructions themselves are supported. Whole-transaction
                // constraints must still prevent approval.
                assert_ne!(ix[0]["type"], "unsupported");
            }
            _ => assert_eq!(ix[0]["type"], "unsupported"),
        }
    }
}

#[test]
fn transport_rejects_oversize_and_untrusted_metadata() {
    for case in corpus()
        .into_iter()
        .filter(|c| c.expected == TransportError)
    {
        // Exercise validation independently: a subprocess startup failure
        // must never satisfy this test by accident.
        assert!(
            proofboy_bridge::read_request(case.render().as_bytes()).is_err(),
            "{}",
            case.name
        );
    }
}

fn unsupported(ix: Instruction) {
    let msg = legacy(key(1), &[ix]);
    msg.sanitize().unwrap();
    let expected = &msg.instructions()[0];
    let review = lean(&envelope("unsupported", msg.clone()));
    assert_eq!(review["status"], "ok");
    assert_eq!(review["approvalEligible"], false);
    let displayed = &review["instructions"][0];
    assert_eq!(displayed["type"], "unsupported");
    assert_eq!(displayed["dataHex"], hex::encode(&expected.data));
    assert_eq!(displayed["accountIndices"], json!(expected.accounts));
}

#[test]
fn token_unpack_accepts_suffixes_that_proofboy_blocks() {
    let plain = token::transfer(
        &spl_token_interface::id(),
        &key(4),
        &key(5),
        &key(1),
        &[],
        123,
    )
    .unwrap();
    for mut ix in [plain, checked(4, 6, 5, 123, 6)] {
        let canonical = ix.data.clone();
        ix.data.push(0xff);
        // The interface reads the fields it needs and leaves the rest unused.
        // Strict review must not authorize unexplained bytes.
        assert_eq!(
            TokenInstruction::unpack(&ix.data).unwrap().pack(),
            canonical
        );
        unsupported(ix);
    }
}

#[test]
fn checked_transfer_needs_two_writes_and_one_signing_authority() {
    let checked_ix = checked(4, 6, 5, 123, 6);
    for slot in [0, 2] {
        let mut bad = checked_ix.clone();
        bad.accounts[slot].is_writable = false;
        unsupported(bad);
    }
    let mut bad = checked_ix;
    // Use a key other than the payer, whose signer privilege is unconditional.
    bad.accounts[3] = AccountMeta::new_readonly(key(9), false);
    unsupported(bad);
    unsupported(
        token::transfer_checked(
            &spl_token_interface::id(),
            &key(4),
            &key(6),
            &key(5),
            &key(9),
            &[&key(1), &key(3)],
            123,
            6,
        )
        .unwrap(),
    );
}

#[test]
fn compute_budget_arity_variants_and_duplicate_price() {
    let mut extra = Budget::set_compute_unit_price(1);
    extra
        .accounts
        .push(AccountMeta::new_readonly(key(2), false));
    unsupported(extra);
    unsupported(Budget::request_heap_frame(32768));
    let msg = legacy(
        key(1),
        &[
            Budget::set_compute_unit_price(1),
            Budget::set_compute_unit_price(2),
            Budget::set_compute_unit_limit(200_000),
            transfer(&key(1), &key(2), 7),
        ],
    );
    let review = lean(&envelope("duplicate-price", msg));
    assert_eq!(review["instructionCount"], 4);
    assert_eq!(review["approvalEligible"], false);
    assert_eq!(review["priorityFeeLamports"], "unknown");
}

#[test]
fn host_data_never_acquires_pin_trust_even_at_index_255() {
    let msg = versioned(&[transfer(&key(1), &key(31), 1)], &tables());
    let host = |msg, addresses: Vec<String>| {
        let mut req = envelope("external", msg);
        req["lookupTables"] = json!([{"key": key(90).to_string(), "addresses": addresses}]);
        let review = lean(&req);
        assert_eq!(review["status"], "ok");
        assert_eq!(review["approvalEligible"], false);
        assert_eq!(review["accounts"][2]["trust"], "untrusted");
        review
    };
    // An exact copy of a pinned table is still host-provided.
    let same = host(
        msg.clone(),
        tables()[0]
            .addresses
            .iter()
            .map(ToString::to_string)
            .collect(),
    );
    assert_eq!(same["instructions"][0]["destination"], key(31).to_string());

    let VersionedMessage::V0(mut large) = msg else {
        unreachable!()
    };
    // Two static keys and 254 loaded keys exactly fill the index space.
    large.address_table_lookups[0].writable_indexes = (2..=255).collect();
    large.instructions[0].accounts[1] = 255;
    large.sanitize().unwrap();
    let full = host(
        VersionedMessage::V0(large),
        (0..=255).map(|n| key(n).to_string()).collect(),
    );
    assert_eq!(full["accounts"].as_array().unwrap().len(), 256);
    assert_eq!(full["accounts"][255]["tableIndex"], 255);
    assert_eq!(full["instructions"][0]["destination"], key(255).to_string());
}
