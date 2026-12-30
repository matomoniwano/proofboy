//! Independent *test* inputs. All keys are synthetic byte strings.
//! No connection to a cluster and no keys capable of signing.
use serde_json::{json, Value};
use solana_hash::Hash;
use solana_instruction::Instruction;
use solana_message::{v0, AddressLookupTableAccount, Message, VersionedMessage};
use solana_pubkey::Pubkey;
use solana_signature::Signature;
use solana_transaction::versioned::VersionedTransaction;
use spl_token_interface::{id, instruction::transfer_checked};

pub fn key(value: u8) -> Pubkey {
    Pubkey::new_from_array([value; 32])
}

/// Two local demo tables, ordered just like the pinned data in the Lean resolver.
pub fn tables() -> [AddressLookupTableAccount; 2] {
    [(90, 30), (91, 40)].map(|(table, first)| AddressLookupTableAccount {
        key: key(table),
        addresses: (first..first + 4).map(key).collect(),
    })
}

pub fn checked(from: u8, mint: u8, to: u8, amount: u64, decimals: u8) -> Instruction {
    transfer_checked(
        &id(),
        &key(from),
        &key(mint),
        &key(to),
        &key(1),
        &[],
        amount,
        decimals,
    )
    .unwrap()
}

pub fn legacy(payer: Pubkey, instructions: &[Instruction]) -> VersionedMessage {
    VersionedMessage::Legacy(Message::new_with_blockhash(
        instructions,
        Some(&payer),
        &Hash::new_from_array([8; 32]),
    ))
}

pub fn versioned(
    instructions: &[Instruction],
    lookups: &[AddressLookupTableAccount],
) -> VersionedMessage {
    VersionedMessage::V0(
        v0::Message::try_compile(
            &key(1),
            instructions,
            lookups,
            Hash::new_from_array([8; 32]),
        )
        .unwrap(),
    )
}

pub fn transaction(message: VersionedMessage) -> VersionedTransaction {
    VersionedTransaction {
        signatures: vec![Signature::default(); message.header().num_required_signatures.into()],
        message,
    }
}

pub fn request(name: &str, input_type: &str, payload: &[u8]) -> Value {
    json!({
        "schemaVersion": 1,
        "requestId": name,
        "inputType": input_type,
        "encoding": "hex",
        "payload": hex::encode(payload),
        "selectedSigner": key(1).to_string(),
        "cluster": "devnet",
        "lookupTables": [],
    })
}

pub fn envelope(name: &str, message: VersionedMessage) -> Value {
    let encoded = bincode::serialize(&transaction(message)).unwrap();
    request(name, "transaction", &encoded)
}

pub fn as_message(name: &str, message: &VersionedMessage) -> Value {
    request(name, "message", &bincode::serialize(message).unwrap())
}
