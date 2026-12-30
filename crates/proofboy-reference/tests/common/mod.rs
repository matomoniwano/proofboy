//! Oracle used only by the SDK tests. The bridge and simulator do not depend on it.
use proofboy_reference::sdk::tables;
use serde_json::{json, Value};
use solana_compute_budget_interface::{self as budget, ComputeBudgetInstruction as Budget};
use solana_message::{
    compiled_instruction::CompiledInstruction, v0::LoadedAddresses, AccountKeys, VersionedMessage,
};
use solana_short_vec::decode_shortu16_len;
use solana_system_interface::{instruction::SystemInstruction, program};
use solana_transaction::versioned::VersionedTransaction;
use spl_token_interface::instruction::TokenInstruction;

pub fn lean(request: &Value) -> Value {
    proofboy_bridge::run_json(request)
        .unwrap_or_else(|err| panic!("{}: {err}", request["requestId"]))
}

fn decimal(amount: u64, decimals: u8) -> String {
    // Independent string-based check against the integer-based Lean formatter.
    let scale = usize::from(decimals);
    if scale == 0 {
        return amount.to_string();
    }
    let mut digits = format!("{amount:0width$}", width = scale + 1);
    digits.insert(digits.len() - scale, '.');
    digits
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

fn resolve(message: &VersionedMessage, review: &Value) -> LoadedAddresses {
    let lookups = message.address_table_lookups().unwrap_or_default();
    assert_eq!(review["lookups"].as_array().unwrap().len(), lookups.len());
    let pinned = tables();
    // Let the SDK's LoadedAddresses::from_iter gather the two separate groups.
    lookups
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let actual = &review["lookups"][i];
            assert_eq!(actual["key"], l.account_key.to_string());
            assert_eq!(actual["writableIndices"], json!(l.writable_indexes));
            assert_eq!(actual["readonlyIndices"], json!(l.readonly_indexes));
            let table = pinned.iter().find(|t| t.key == l.account_key).unwrap();
            let load = |idx: &u8| table.addresses[*idx as usize];
            LoadedAddresses {
                writable: l.writable_indexes.iter().map(load).collect(),
                readonly: l.readonly_indexes.iter().map(load).collect(),
            }
        })
        .collect()
}

fn check_payment(ix: &CompiledInstruction, keys: &AccountKeys<'_>, actual: &Value) {
    let addr = |n: usize| keys[ix.accounts[n] as usize].to_string();
    let program_id = keys[ix.program_id_index as usize];
    let destination = if program_id == program::id() {
        let SystemInstruction::Transfer { lamports } = bincode::deserialize(&ix.data).unwrap()
        else {
            panic!("Expected a system transfer")
        };
        assert_eq!(actual["type"], "solTransfer");
        assert_eq!(actual["lamports"], lamports.to_string());
        assert_eq!(
            actual["displayAmount"],
            format!("{} SOL", decimal(lamports, 9))
        );
        1
    } else {
        assert_eq!(program_id, spl_token_interface::id());
        let (destination, authority, amount) = match TokenInstruction::unpack(&ix.data).unwrap() {
            TokenInstruction::Transfer { amount } => {
                assert_eq!(actual["type"], "tokenTransfer");
                assert!(actual.get("mint").is_none() && actual.get("decimals").is_none());
                assert_eq!(actual["displayAmount"], format!("{amount} raw units"));
                (1, 2, amount)
            }
            TokenInstruction::TransferChecked { amount, decimals } => {
                assert_eq!(actual["type"], "tokenTransferChecked");
                assert_eq!(actual["mint"], addr(1));
                assert_eq!(actual["decimals"], decimals);
                assert_eq!(actual["displayAmount"], decimal(amount, decimals));
                (2, 3, amount)
            }
            other => panic!("Unexpected token instruction {other:?}"),
        };
        assert_eq!(actual["authority"], addr(authority));
        assert_eq!(actual["amount"], amount.to_string());
        destination
    };
    assert_eq!(actual["source"], addr(0));
    assert_eq!(actual["destination"], addr(destination));
    assert_eq!(actual["selfTransfer"], addr(0) == addr(destination));
}

fn check_instructions(
    message: &VersionedMessage,
    keys: &AccountKeys<'_>,
    bytes: &[u8],
    review: &Value,
) {
    let (mut limit, mut price) = (None, None);
    assert_eq!(review["instructionCount"], message.instructions().len());
    for (i, ix) in message.instructions().iter().enumerate() {
        let actual = &review["instructions"][i];
        let program = keys[ix.program_id_index as usize];
        assert_eq!(actual["index"], i);
        assert_eq!(actual["programIdIndex"], ix.program_id_index);
        assert_eq!(actual["programId"], program.to_string());
        assert_eq!(actual["accountIndices"], json!(ix.accounts));
        assert_eq!(actual["dataHex"], hex::encode(&ix.data));
        let start = actual["start"].as_u64().unwrap() as usize;
        let stop = actual["stop"].as_u64().unwrap() as usize;
        assert_eq!(&bytes[start..stop], bincode::serialize(ix).unwrap());
        if program == budget::id() {
            match ix.data[0] {
                2 => {
                    let units = u32::from_le_bytes(ix.data[1..].try_into().unwrap());
                    assert_eq!(Budget::set_compute_unit_limit(units).data, ix.data);
                    assert_eq!(actual["type"], "computeUnitLimit");
                    assert_eq!(actual["units"], units);
                    limit = Some(u128::from(units));
                }
                3 => {
                    let micros = u64::from_le_bytes(ix.data[1..].try_into().unwrap());
                    assert_eq!(Budget::set_compute_unit_price(micros).data, ix.data);
                    assert_eq!(actual["type"], "computeUnitPrice");
                    assert_eq!(actual["microLamports"], micros.to_string());
                    price = Some(u128::from(micros));
                }
                _ => panic!("Expected supported budget instruction"),
            }
        } else {
            check_payment(ix, keys, actual);
        }
    }
    let expected = match (limit, price) {
        (Some(l), Some(p)) => (l * p).div_ceil(1_000_000).to_string(),
        _ => "unknown".to_owned(),
    };
    assert_eq!(review["priorityFeeLamports"], expected);
}

/// Deserialize the supplied raw bytes with the official SDK even when the
/// generator originally constructed the message. Do not reuse its in-memory data.
pub fn check_supported(request: &Value, review: &Value) {
    assert_eq!(review["status"], "ok", "{review}");
    assert_eq!(review["approvalEligible"], true, "{review}");
    assert_eq!(review["blockers"], json!([]));
    let raw = hex::decode(request["payload"].as_str().unwrap()).unwrap();
    let (message, offset, slots) = if request["inputType"] == "transaction" {
        let tx: VersionedTransaction = bincode::deserialize(&raw).unwrap();
        tx.sanitize().unwrap();
        let (count, prefix) = decode_shortu16_len(&raw).unwrap();
        assert_eq!(count, tx.signatures.len());
        (tx.message, prefix + 64 * count, count)
    } else {
        let msg: VersionedMessage = bincode::deserialize(&raw).unwrap();
        msg.sanitize().unwrap();
        (msg, 0, 0)
    };
    let version = match &message {
        VersionedMessage::Legacy(_) => "legacy",
        VersionedMessage::V0(_) => "v0",
    };
    let header = message.header();
    let signer_count = usize::from(header.num_required_signatures);
    let statics = message.static_account_keys();
    let strings: Vec<_> = statics.iter().map(ToString::to_string).collect();
    assert_eq!(review["version"], version);
    assert_eq!(review["consumed"], raw.len());
    assert_eq!(review["signatureCount"], slots);
    assert_eq!(
        review["signatureOffsets"],
        json!((0..slots).map(|i| 1 + 64 * i).collect::<Vec<_>>())
    );
    assert_eq!(review["messageOffset"], offset);
    assert_eq!(review["messageHex"], hex::encode(&raw[offset..]));
    assert_eq!(bincode::serialize(&message).unwrap(), &raw[offset..]);
    assert_eq!(
        review["header"],
        json!({
            "requiredSignatures": header.num_required_signatures,
            "readonlySigned": header.num_readonly_signed_accounts,
            "readonlyUnsigned": header.num_readonly_unsigned_accounts,
        })
    );
    assert_eq!(review["staticAccounts"], json!(strings));
    assert_eq!(review["feePayer"], strings[0]);
    assert_eq!(review["requiredSigners"], json!(strings[..signer_count]));
    assert_eq!(
        review["recentBlockhash"],
        message.recent_blockhash().to_string()
    );

    let loaded = resolve(&message, review);
    let keys = AccountKeys::new(statics, Some(&loaded));
    assert_eq!(review["accounts"].as_array().unwrap().len(), keys.len());
    for (i, key) in keys.iter().enumerate() {
        let actual = &review["accounts"][i];
        assert_eq!(actual["key"], key.to_string());
        assert_eq!(actual["signer"], message.is_signer(i));
        // Supported fixtures never request mutable program IDs or reserved keys.
        assert_eq!(actual["writable"], message.is_maybe_writable(i, None));
        assert_eq!(
            actual["trust"],
            if i < statics.len() {
                "staticKey"
            } else {
                "pinnedDemo"
            }
        );
    }
    check_instructions(&message, &keys, &raw, review);
}
