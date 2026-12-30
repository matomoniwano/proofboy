//! Version 1 wire types. Missing required fields always fail deserialization.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Request {
    pub schema_version: u8,
    pub request_id: String,
    pub input_type: String,
    pub encoding: String,
    pub payload: String,
    pub selected_signer: String,
    pub cluster: String,
    pub lookup_tables: Vec<LookupTable>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LookupTable {
    pub key: String,
    pub addresses: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum Response {
    Ok(Box<Review>),
    Error(Failure),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Failure {
    pub schema_version: u8,
    pub request_id: String,
    pub approval_eligible: bool,
    pub error: ParseError,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ParseError {
    pub code: String,
    pub offset: usize,
    pub field: String,
    pub expected: u64,
    pub actual: u64,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Review {
    pub schema_version: u8,
    pub request_id: String,
    pub approval_eligible: bool,
    pub input_type: String,
    pub cluster: String,
    pub selected_signer: String,
    pub policy_version: u8,
    pub version: String,
    pub message_hex: String,
    pub message_offset: usize,
    pub consumed: usize,
    pub signature_count: usize,
    pub signature_offsets: Vec<usize>,
    pub header: Header,
    pub fee_payer: String,
    pub required_signers: Vec<String>,
    pub recent_blockhash: String,
    pub static_accounts: Vec<String>,
    pub accounts: Vec<Account>,
    pub lookups: Vec<Lookup>,
    pub instruction_count: usize,
    pub instructions: Vec<Instruction>,
    pub priority_fee_lamports: String,
    pub warnings: Vec<String>,
    pub blockers: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Header {
    pub required_signatures: u8,
    pub readonly_signed: u8,
    pub readonly_unsigned: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Account {
    pub key: String,
    pub signer: bool,
    pub writable: bool,
    pub trust: Trust,
    pub table: String,
    pub table_index: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Trust {
    StaticKey,
    PinnedDemo,
    Untrusted,
    Unresolved,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Lookup {
    pub key: String,
    pub writable_indices: Vec<u8>,
    pub readonly_indices: Vec<u8>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Instruction {
    pub index: usize,
    pub program: String,
    pub program_id: String,
    pub program_id_index: u8,
    pub account_indices: Vec<u8>,
    pub data_hex: String,
    pub start: usize,
    pub stop: usize,
    #[serde(flatten)]
    pub effect: Effect,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Effect {
    SolTransfer {
        source: String,
        destination: String,
        lamports: String,
        display_amount: String,
        self_transfer: bool,
    },
    TokenTransfer {
        source: String,
        destination: String,
        authority: String,
        amount: String,
        display_amount: String,
        self_transfer: bool,
    },
    TokenTransferChecked {
        source: String,
        destination: String,
        authority: String,
        mint: String,
        amount: String,
        decimals: u8,
        display_amount: String,
        self_transfer: bool,
    },
    ComputeUnitLimit {
        units: u32,
    },
    ComputeUnitPrice {
        micro_lamports: String,
    },
    Unsupported {
        reason: String,
    },
}
