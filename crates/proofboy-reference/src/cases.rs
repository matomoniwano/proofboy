use crate::{
    sdk::*,
    Case,
    Outcome::{self, *},
};
use serde_json::{json, Value};
use solana_compute_budget_interface::ComputeBudgetInstruction as Budget;
use solana_instruction::Instruction;
use solana_message::VersionedMessage;
use solana_pubkey::Pubkey;
use solana_signature::Signature;
use solana_system_interface::instruction::transfer;
use spl_token_interface::instruction as token;

const DEMO_AMOUNT: u64 = 1_250_000_000;
type Label = &'static str;

pub fn corpus() -> Vec<Case> {
    let mut cases = Vec::new();
    supported(&mut cases);
    malformed(&mut cases);
    adversarial(&mut cases);
    cases
}

fn sol(to: u8, lamports: u64) -> Instruction {
    transfer(&key(1), &key(to), lamports)
}

fn demo() -> VersionedMessage {
    legacy(key(1), &[sol(2, DEMO_AMOUNT)])
}

fn v0_payment() -> VersionedMessage {
    versioned(&[sol(31, DEMO_AMOUNT)], &tables())
}

fn supported(cases: &mut Vec<Case>) {
    let mut add = |name, description, message| {
        cases.push(Case {
            category: "valid",
            name,
            expected: Eligible,
            description,
            request: envelope(name, message),
        })
    };
    for (name, description, amount) in [
        ("one-lamport", "Smallest nonzero SOL amount.", 1),
        ("one-sol", "One whole SOL.", 1_000_000_000),
        (
            "legacy-sol-transfer",
            "1.25 SOL for the default demo.",
            DEMO_AMOUNT,
        ),
        ("zero-transfer", "Zero SOL is still an instruction.", 0),
        (
            "maximum-u64",
            "Largest unsigned amount, without a balance assumption.",
            u64::MAX,
        ),
    ] {
        add(name, description, legacy(key(1), &[sol(2, amount)]));
    }
    add(
        "different-fee-payer",
        "The second signer is the transfer source.",
        legacy(key(9), &[sol(2, 7)]),
    );
    add(
        "multiple-transfers",
        "Two payments with different recipients.",
        legacy(key(1), &[sol(2, 1), sol(3, 2)]),
    );
    add(
        "self-transfer",
        "The same index appears twice, with no distinct recipient.",
        legacy(key(1), &[sol(1, 99)]),
    );
    let plain = token::transfer(
        &spl_token_interface::id(),
        &key(4),
        &key(5),
        &key(1),
        &[],
        123,
    )
    .unwrap();
    add(
        "spl-transfer",
        "Unchecked transfer without mint or precision.",
        legacy(key(1), &[plain]),
    );
    for (name, decimals, amount) in [
        ("spl-checked", 0, 500),
        ("spl-checked-six", 6, 1_234_567),
        ("spl-checked-nine", 9, 1),
        ("spl-checked-max-decimals", 255, 1),
    ] {
        add(
            name,
            "Instruction-supplied decimals, unverified token accounts.",
            legacy(key(1), &[checked(4, 6, 5, amount, decimals)]),
        );
    }
    add(
        "v0-no-lookups",
        "Versioned message without any tables.",
        versioned(&[sol(2, 5)], &[]),
    );
    add(
        "v0-writable",
        "Writable recipient from pinned table 90.",
        v0_payment(),
    );
    add(
        "v0-multiple-lookups",
        "One recipient per pinned table.",
        versioned(&[sol(31, DEMO_AMOUNT), sol(42, 7)], &tables()),
    );
    add(
        "v0-mixed-lookups",
        "Both tables supply writable token accounts and readonly mints.",
        versioned(
            &[checked(41, 30, 31, 25, 3), checked(32, 43, 40, 50, 4)],
            &tables(),
        ),
    );
    add(
        "compute-budget",
        "200,001 units at 5 micro-lamports each round up to 2 lamports.",
        legacy(
            key(1),
            &[
                Budget::set_compute_unit_limit(200_001),
                Budget::set_compute_unit_price(5),
                sol(2, 1),
            ],
        ),
    );
    add(
        "compute-price-only",
        "The unit limit and fee bound are unknown.",
        legacy(key(1), &[Budget::set_compute_unit_price(5), sol(2, 1)]),
    );
    add(
        "compute-max",
        "Requested upper bound exceeds u64. Network caps and runtime fees may differ.",
        legacy(
            key(1),
            &[
                Budget::set_compute_unit_limit(u32::MAX),
                Budget::set_compute_unit_price(u64::MAX),
                sol(2, 1),
            ],
        ),
    );
    let mut tx = transaction(legacy(key(9), &[sol(2, 7)]));
    tx.signatures[0] = Signature::from([17u8; 64]);
    let name = "partially-signed";
    cases.push(Case {
        category: "valid",
        name,
        expected: Eligible,
        description: "One synthetic nonzero slot and one empty slot. Neither is verified.",
        request: request(name, "transaction", &bincode::serialize(&tx).unwrap()),
    });
    for (name, msg) in [("legacy-message", demo()), ("v0-message", v0_payment())] {
        cases.push(Case {
            category: "valid",
            name,
            expected: Eligible,
            description: "Explicit message-only input without signature slots.",
            request: as_message(name, &msg),
        });
    }
}

fn malformed(cases: &mut Vec<Case>) {
    let push = |name, expected, description, request| Case {
        category: "invalid",
        name,
        expected,
        description,
        request,
    };
    let bytes = bincode::serialize(&transaction(demo())).unwrap();
    // The SDK fixture has a one-byte signature count and one signature slot.
    assert_eq!(bytes.len(), 215);
    let mut raw = |name, description, input: &[u8]| {
        cases.push(push(
            name,
            Invalid,
            description,
            request(name, "transaction", input),
        ))
    };
    raw("empty", "Empty serialized transaction.", &[]);
    raw("truncated-signature", "One incomplete slot.", &bytes[..64]);
    raw(
        "truncated-key",
        "First static key is incomplete.",
        &bytes[..99],
    );
    raw(
        "truncated-blockhash",
        "Missing the last blockhash byte.",
        &bytes[..196],
    );
    raw(
        "unsupported-v1-envelope",
        "Distinct version 1 envelope prefix.",
        &[0x81, 0, 0],
    );
    raw(
        "truncated-shortvec",
        "Continuation without the next byte.",
        &[0x80],
    );
    raw(
        "overflow-shortvec",
        "Third byte out of range.",
        &[0xff, 0xff, 4],
    );
    raw(
        "overlong-shortvec",
        "Continuation past three bytes.",
        &[0x80, 0x80, 0x80],
    );
    raw(
        "alias-shortvec",
        "Noncanonical number of keys.",
        &[&bytes[..68], &[0x83, 0], &bytes[69..]].concat(),
    );
    raw(
        "excessive-vector-length",
        "65,535 declared static accounts.",
        &[&bytes[..68], &[0xff, 0xff, 3]].concat(),
    );
    raw(
        "trailing-bytes",
        "One trailing byte after a valid message.",
        &[bytes.as_slice(), &[1]].concat(),
    );
    raw(
        "invalid-signature-count",
        "Two complete slots for a one-signer message.",
        &[&[2u8][..], &[0; 128], &bytes[65..]].concat(),
    );
    for (name, offset, value, reason) in [
        (
            "unsupported-version",
            65,
            0x82,
            "Unsupported message version inside envelope.",
        ),
        ("invalid-header", 66, 1, "Payer cannot be readonly."),
        (
            "invalid-unsigned-header",
            67,
            3,
            "Too many readonly unsigned keys.",
        ),
        (
            "invalid-program-index",
            198,
            3,
            "Program index out of bounds.",
        ),
        ("payer-as-program", 198, 0, "Program index cannot be zero."),
        (
            "invalid-account-index",
            201,
            3,
            "Destination index out of bounds.",
        ),
    ] {
        let mut altered = bytes.clone();
        altered[offset] = value;
        raw(name, reason, &altered);
    }

    let mut oversized = sol(2, 1);
    oversized.data.resize(1029, 1);
    let oversized = legacy(key(1), &[oversized]);
    assert_eq!(bincode::serialized_size(&oversized).unwrap(), 1168);
    let name = "oversized";
    cases.push(push(
        name,
        TransportError,
        "1,233 bytes in the explicit transaction envelope.",
        envelope(name, oversized.clone()),
    ));
    let name = "oversized-implied-envelope";
    cases.push(push(
        name,
        Invalid,
        "1,168 message bytes plus 65 bytes of required envelope.",
        as_message(name, &oversized),
    ));

    for (name, reason) in [
        (
            "empty-lookup",
            "A lookup must reference at least one index.",
        ),
        (
            "invalid-lookup-index",
            "Index out of range in a pinned table.",
        ),
        (
            "loaded-program",
            "Program ID may only refer to a static key.",
        ),
        (
            "excessive-account-space",
            "Two static keys plus 255 loaded keys exceed 256.",
        ),
    ] {
        let VersionedMessage::V0(mut message) = v0_payment() else {
            unreachable!()
        };
        let lookup = &mut message.address_table_lookups[0];
        match name {
            "empty-lookup" => {
                lookup.writable_indexes.clear();
                message.instructions.clear();
            }
            "invalid-lookup-index" => lookup.writable_indexes = vec![4],
            "loaded-program" => message.instructions[0].program_id_index = 2,
            _ => lookup.writable_indexes = vec![0; 255],
        }
        cases.push(push(
            name,
            Invalid,
            reason,
            envelope(name, VersionedMessage::V0(message)),
        ));
    }
    for (name, reason) in [
        ("incorrect-discriminator", "Unsupported System opcode."),
        (
            "incorrect-data-length",
            "Incomplete transfer amount in otherwise valid instruction.",
        ),
        (
            "extra-transfer-account",
            "Strict transfer profile requires exactly two accounts.",
        ),
        (
            "readonly-destination",
            "Destination lacks write permission.",
        ),
    ] {
        let mut ix = sol(2, 10);
        match name {
            "incorrect-discriminator" => ix.data[0] = 255,
            "incorrect-data-length" => {
                ix.data.pop();
            }
            "extra-transfer-account" => ix.accounts.push(ix.accounts[1].clone()),
            _ => ix.accounts[1].is_writable = false,
        }
        cases.push(push(
            name,
            Blocked,
            reason,
            envelope(name, legacy(key(1), &[ix])),
        ));
    }
}

/// Adding a multiple of 58^8 preserves eight Base58 suffix digits.
/// The small change also leaves the beginning of this key intact.
fn similar_recipient() -> Pubkey {
    let mut bytes = key(2).to_bytes();
    let last = u64::from_be_bytes([2; 8]) + 58u64.pow(8);
    bytes[24..].copy_from_slice(&last.to_be_bytes());
    let other = Pubkey::new_from_array(bytes);
    let a = key(2).to_string();
    let b = other.to_string();
    assert_ne!(a, b);
    assert!(b.starts_with(&a[..8]) && b.ends_with(&a[a.len() - 8..]));
    other
}

fn adversarial(cases: &mut Vec<Case>) {
    let mut add = |name: Label, expected: Outcome, description: Label, request: Value| {
        cases.push(Case {
            category: "adversarial",
            name,
            expected,
            description,
            request,
        })
    };
    let mut program = |name, expected, description, instructions: &[Instruction]| {
        add(
            name,
            expected,
            description,
            envelope(name, legacy(key(1), instructions)),
        )
    };
    let mut fake = sol(3, 77);
    fake.program_id = key(99);
    program(
        "fake-system-program",
        Blocked,
        "Correct transfer data with a different program ID.",
        &[fake.clone()],
    );
    program(
        "malicious-hidden-instruction",
        Blocked,
        "A valid payment followed by a lookalike program.",
        &[sol(2, DEMO_AMOUNT), fake],
    );
    let change = token::set_authority(
        &spl_token_interface::id(),
        &key(4),
        Some(&key(99)),
        token::AuthorityType::AccountOwner,
        &key(1),
        &[],
    )
    .unwrap();
    program(
        "hidden-authority-change",
        Blocked,
        "A payment followed by SPL SetAuthority.",
        &[sol(2, 1), change],
    );
    program(
        "hidden-second-transfer",
        Eligible,
        "Two supported payments require two separate reviews.",
        &[sol(2, DEMO_AMOUNT), sol(3, 999)],
    );
    program(
        "large-token-amount",
        Eligible,
        "One more than 2^53. Preserve all digits.",
        &[checked(4, 6, 5, 9_007_199_254_740_993, 6)],
    );
    program(
        "similar-recipients",
        Eligible,
        "Only the middle of the two addresses differs.",
        &[sol(2, 1), transfer(&key(1), &similar_recipient(), 1)],
    );
    program(
        "repeated-references",
        Eligible,
        "Same token account in source and destination positions.",
        &[checked(4, 6, 4, 1, 6)],
    );
    let mut token22 = checked(4, 6, 5, 7, 2);
    token22.program_id = "TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb"
        .parse()
        .unwrap();
    program(
        "token-2022",
        Blocked,
        "TransferChecked layout cannot reveal extension behavior from account state.",
        &[token22],
    );
    let multi = token::transfer(
        &spl_token_interface::id(),
        &key(4),
        &key(5),
        &key(9),
        &[&key(1), &key(2)],
        10,
    )
    .unwrap();
    program(
        "token-multisig",
        Blocked,
        "Extra signer accounts fall outside the single-authority profile.",
        &[multi],
    );
    program(
        "duplicate-budget",
        Blocked,
        "Competing requested limits.",
        &[
            Budget::set_compute_unit_limit(200),
            Budget::set_compute_unit_limit(300),
            sol(2, 1),
        ],
    );
    program(
        "empty-instruction-list",
        Blocked,
        "No action to authorize.",
        &[],
    );
    let mut unauth = sol(2, 1);
    unauth.accounts[0].pubkey = key(3);
    unauth.accounts[0].is_signer = false;
    program(
        "unsigned-source",
        Blocked,
        "Writable source is not a required signer.",
        &[unauth],
    );
    program(
        "replaced-payment",
        Eligible,
        "New bytes after the default demo require a fresh review. A stale response must fail.",
        &[sol(3, DEMO_AMOUNT)],
    );

    let name = "duplicate-key";
    let VersionedMessage::Legacy(mut dup) = demo() else {
        unreachable!()
    };
    dup.account_keys[1] = dup.account_keys[0];
    add(
        name,
        Blocked,
        "Two list entries contain the same public key.",
        envelope(name, VersionedMessage::Legacy(dup)),
    );
    let name = "different-signer";
    let mut wrong = envelope(name, demo());
    wrong["selectedSigner"] = json!(key(3).to_string());
    add(
        name,
        Blocked,
        "Device key absent from required signers.",
        wrong,
    );
    let name = "spoofed-metadata";
    let mut metadata = envelope(name, legacy(key(1), &[checked(4, 6, 5, 500_000, 6)]));
    metadata["tokenMetadata"] = json!({"symbol":"SOL","decimals":9});
    add(
        name,
        TransportError,
        "Reject a host-supplied ticker and false precision.",
        metadata,
    );
    let name = "unresolved-lookup";
    let VersionedMessage::V0(mut missing) = v0_payment() else {
        unreachable!()
    };
    missing.address_table_lookups[0].account_key = key(92);
    add(
        name,
        Blocked,
        "Table is neither pinned nor supplied.",
        envelope(name, VersionedMessage::V0(missing)),
    );
    let name = "lookup-substitution";
    let mut substitution = envelope(name, v0_payment());
    substitution["lookupTables"] = json!([{"key": key(90).to_string(), "addresses": [key(30).to_string(), key(99).to_string()]}]);
    add(
        name,
        Blocked,
        "Untrusted table shadows a local pin and substitutes a new recipient.",
        substitution.clone(),
    );
    let name = "fake-trust-flag";
    substitution["requestId"] = json!(name);
    substitution["lookupTables"][0]["trusted"] = json!(true);
    add(
        name,
        TransportError,
        "A host trust flag has no authority.",
        substitution,
    );
}
