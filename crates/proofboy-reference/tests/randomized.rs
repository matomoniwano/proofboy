//! Deterministic property suite. Run with cargo test -p proofboy-reference --test randomized.
mod common;
use common::{check_supported, lean};
use proofboy_reference::sdk::*;
use proptest::{prelude::*, test_runner::RngSeed};
use solana_pubkey::Pubkey;
use solana_short_vec::ShortU16;
use solana_system_interface::instruction::transfer;

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 24,
        rng_seed: RngSeed::Fixed(0x5052_4f4f_4642_4f59),
        failure_persistence: None,
        max_shrink_iters: 16,
        ..ProptestConfig::default()
    })]

    #[test]
    fn arbitrary_input_is_safe(data in prop::collection::vec(any::<u8>(), 0..=1232), full in any::<bool>()) {
        let req = request("arbitrary", if full { "transaction" } else { "message" }, &data);
        let out = lean(&req);
        if out["approvalEligible"] == true {
            check_supported(&req, &out);
        } else {
            prop_assert_eq!(&out["approvalEligible"], false);
            prop_assert!(out["status"] == "error" || !out["blockers"].as_array().unwrap().is_empty());
        }
    }

    #[test]
    fn payments_keep_order_and_precision(
        recipient in any::<[u8;32]>(), lamports in any::<u64>(),
        tokens in any::<u64>(), decimals in any::<u8>(), order in 0usize..6,
    ) {
        let other = Pubkey::new_from_array(recipient);
        prop_assume!(other != Pubkey::default() && other != spl_token_interface::id());
        let mut ix = [
            transfer(&key(1), &other, lamports),
            checked(4, 6, 5, tokens, decimals),
            transfer(&key(1), &key(2), !lamports),
        ];
        ix.rotate_left(order % 3);
        if order >= 3 { ix.reverse(); }
        let req = envelope("ordered", legacy(key(1), &ix));
        check_supported(&req, &lean(&req));
    }

    #[test]
    fn both_lookup_groups_follow_table_order(
        first in 0u8..4, second in 0u8..4, flip in any::<bool>(),
        tokens in any::<u64>(), full in any::<bool>(),
    ) {
        let mut pins = tables();
        if flip { pins.reverse(); }
        let a = 30 + first;
        let b = 40 + second;
        let msg = versioned(&[
            checked(a, b ^ 1, b, tokens, 6),
            checked(b, a ^ 1, a, !tokens, 9),
        ], &pins);
        let req = if full { envelope("mixed", msg) } else { as_message("mixed", &msg) };
        check_supported(&req, &lean(&req));
    }

    #[test]
    fn canonical_sdk_lengths_preserve_exact_unknown_data(
        n in 0usize..=1028, byte in any::<u8>(),
    ) {
        // Keep the unknown payload opaque. The longest case fills 1,232 bytes.
        let mut ix = transfer(&key(1), &key(2), 1);
        ix.program_id = key(99);
        ix.data = vec![byte; n];
        let raw = bincode::serialize(&transaction(legacy(key(1), &[ix]))).unwrap();
        let len = bincode::serialize(&ShortU16(n as u16)).unwrap();
        prop_assert_eq!(&raw[202..202 + len.len()], len);
        let review = lean(&request("lengths", "transaction", &raw));
        prop_assert_eq!(&review["status"], "ok");
        prop_assert_eq!(&review["approvalEligible"], false);
        prop_assert_eq!(review["instructions"][0]["dataHex"].as_str().unwrap(), hex::encode(vec![byte; n]));
    }

    #[test]
    fn truncated_sdk_messages_cannot_approve(cut in any::<usize>(), full in any::<bool>()) {
        let msg = versioned(&[transfer(&key(1), &key(31), 7)], &tables());
        let (kind, raw) = if full {
            ("transaction", bincode::serialize(&transaction(msg)).unwrap())
        } else {
            ("message", bincode::serialize(&msg).unwrap())
        };
        let review = lean(&request("truncated", kind, &raw[..cut % raw.len()]));
        prop_assert_eq!(&review["status"], "error");
        prop_assert_eq!(&review["approvalEligible"], false);
    }

    #[test]
    fn targeted_mutations_never_hide_invalid_program_or_recipient(
        bad_index in 3u8..=255, position in 0usize..4,
    ) {
        let msg = legacy(key(1), &[transfer(&key(1), &key(2), 1)]);
        let mut bytes = bincode::serialize(&transaction(msg)).unwrap();
        // Program index, source index, destination index, instruction discriminator.
        bytes[[198, 200, 201, 203][position]] = bad_index;
        let review = lean(&request("mutation", "transaction", &bytes));
        prop_assert_eq!(&review["approvalEligible"], false);
        if position == 3 {
            prop_assert_eq!(&review["instructions"][0]["type"], "unsupported");
        } else {
            prop_assert_eq!(&review["status"], "error");
        }
    }
}
