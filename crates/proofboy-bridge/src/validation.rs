//! Check protocol invariants and cross-references. No program data is decoded here.
use crate::protocol::*;
use std::collections::HashSet;

fn require(condition: bool, msg: &str) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(msg.into())
    }
}

fn printable(s: &str) -> bool {
    !s.trim().is_empty() && s.bytes().all(|b| (32..=126).contains(&b))
}

fn key(s: &str) -> bool {
    (32..=44).contains(&s.len()) && bs58::decode(s).onto(&mut [0; 32][..]) == Ok(32)
}

fn decimal(s: &str) -> bool {
    s.parse::<u64>().is_ok_and(|n| n.to_string() == s)
}

// Validate the pair of strings emitted by Lean without producing a display
// value here. Comparing digits works even for 255 decimal places.
fn display(s: &str, raw: &str, scale: usize) -> bool {
    let (whole, fraction) = s.split_once('.').unwrap_or((s, ""));
    if !decimal(whole)
        || s.ends_with('.')
        || fraction.len() > scale
        || fraction.ends_with('0')
        || !fraction.bytes().all(|b| b.is_ascii_digit())
    {
        return false;
    }
    let padded = format!("{whole}{fraction}{}", "0".repeat(scale - fraction.len()));
    padded.trim_start_matches('0') == raw.trim_start_matches('0')
}

impl Request {
    pub fn validate(&self) -> Result<(), String> {
        require(
            self.schema_version == 1
                && (1..=64).contains(&self.request_id.len())
                && self
                    .request_id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)),
            "Invalid request ID or schema",
        )?;
        require(
            matches!(self.input_type.as_str(), "message" | "transaction")
                && self.encoding == "hex"
                && self.payload.len() % 2 == 0
                && self.payload.bytes().all(|b| b.is_ascii_hexdigit()),
            "Expected explicit input type and hex payload",
        )?;
        require(self.payload.len() <= 2 * 1232, "Input exceeds 1,232 bytes")?;
        require(
            key(&self.selected_signer)
                && matches!(
                    self.cluster.as_str(),
                    "devnet" | "testnet" | "mainnet-beta" | "localnet"
                ),
            "Invalid signer or cluster",
        )?;
        let mut seen = HashSet::new();
        require(
            self.lookup_tables.len() <= 32
                && self.lookup_tables.iter().all(|t| {
                    key(&t.key)
                        && seen.insert(&t.key)
                        && t.addresses.len() <= 256
                        && t.addresses.iter().all(|a| key(a))
                }),
            "Invalid external table data",
        )
    }
}

impl Response {
    pub(crate) fn validate(&self, req: &Request) -> Result<(), String> {
        match self {
            Self::Error(f) => require(
                f.schema_version == 1
                    && f.request_id == req.request_id
                    && !f.approval_eligible
                    && printable(&f.error.code)
                    && printable(&f.error.message)
                    && printable(&f.error.field),
                "Invalid or stale Lean error",
            ),
            Self::Ok(r) => r.validate(req),
        }
    }
}

impl Review {
    fn validate(&self, req: &Request) -> Result<(), String> {
        require(
            self.schema_version == 1
                && self.policy_version == 1
                && self.request_id == req.request_id
                && self.input_type == req.input_type
                && self.cluster == req.cluster
                && self.selected_signer == req.selected_signer,
            "Stale or mismatched Lean response",
        )?;
        let input = req.payload.to_ascii_lowercase();
        let signers = self.header.required_signatures as usize;
        let envelope = self.input_type == "transaction";
        let prefix = if envelope { 1 + 64 * signers } else { 0 };
        require(
            self.consumed == input.len() / 2
                && self.consumed <= 1232
                && self.message_offset == prefix
                && self.signature_count == if envelope { signers } else { 0 }
                && self
                    .signature_offsets
                    .iter()
                    .copied()
                    .eq((0..self.signature_count).map(|i| 1 + 64 * i))
                && input.get(prefix * 2..) == Some(&self.message_hex)
                && !self.message_hex.is_empty()
                && matches!(self.version.as_str(), "legacy" | "v0")
                && (self.version == "v0") == self.message_hex.starts_with("80"),
            "Lean returned a different message",
        )?;
        let statics = self.static_accounts.len();
        require(
            signers > self.header.readonly_signed as usize
                && signers + self.header.readonly_unsigned as usize <= statics
                && self.static_accounts.get(..signers) == Some(&self.required_signers)
                && self.required_signers.first() == Some(&self.fee_payer)
                && key(&self.recent_blockhash)
                && (self.version == "v0" || self.lookups.is_empty()),
            "Inconsistent review header",
        )?;
        self.validate_accounts(req)?;
        require(
            self.instruction_count == self.instructions.len()
                && self
                    .warnings
                    .iter()
                    .chain(&self.blockers)
                    .all(|s| printable(s))
                && (self.priority_fee_lamports == "unknown"
                    || self
                        .priority_fee_lamports
                        .parse::<u128>()
                        .is_ok_and(|n| n.to_string() == self.priority_fee_lamports)),
            "Malformed instruction count, warnings or fees",
        )?;
        let mut end = self.message_offset;
        for (n, ix) in self.instructions.iter().enumerate() {
            require(
                ix.index == n && ix.start >= end && ix.start < ix.stop && ix.stop <= self.consumed,
                "Inconsistent instruction spans",
            )?;
            ix.validate(self, &input[ix.start * 2..ix.stop * 2])?;
            end = ix.stop;
        }
        if self.approval_eligible {
            require(
                !self.instructions.is_empty()
                    && self.required_signers.contains(&self.selected_signer)
                    && self.blockers.is_empty()
                    && self
                        .accounts
                        .iter()
                        .all(|a| matches!(a.trust, Trust::StaticKey | Trust::PinnedDemo))
                    && self
                        .accounts
                        .iter()
                        .map(|a| &a.key)
                        .collect::<HashSet<_>>()
                        .len()
                        == self.accounts.len()
                    && self
                        .instructions
                        .iter()
                        .all(|i| !matches!(i.effect, Effect::Unsupported { .. })),
                "Approval conflicts with review",
            )?;
        }
        Ok(())
    }

    fn validate_accounts(&self, req: &Request) -> Result<(), String> {
        let statics = self.static_accounts.len();
        let signed = self.required_signers.len();
        require(
            statics <= self.accounts.len() && self.accounts.len() <= 256,
            "Inconsistent account count",
        )?;
        for (i, a) in self.accounts[..statics].iter().enumerate() {
            let writable_end = if i < signed {
                signed - self.header.readonly_signed as usize
            } else {
                statics - self.header.readonly_unsigned as usize
            };
            require(
                a.key == self.static_accounts[i]
                    && key(&a.key)
                    && a.signer == (i < signed)
                    && a.writable == (i < writable_end)
                    && a.trust == Trust::StaticKey
                    && a.table.is_empty(),
                "Inconsistent static account",
            )?;
        }
        let mut loaded = self.accounts[statics..].iter();
        for writable in [true, false] {
            for table in &self.lookups {
                require(
                    key(&table.key)
                        && (!table.writable_indices.is_empty()
                            || !table.readonly_indices.is_empty()),
                    "Malformed lookup reference",
                )?;
                let host = req.lookup_tables.iter().find(|t| t.key == table.key);
                let entries = if writable {
                    &table.writable_indices
                } else {
                    &table.readonly_indices
                };
                for &index in entries {
                    let a = loaded.next().ok_or("Missing loaded address")?;
                    require(
                        a.table == table.key
                            && a.table_index == index
                            && !a.signer
                            && a.writable == writable
                            && match (a.trust, host) {
                                (Trust::Unresolved, None) => a.key.is_empty(),
                                (Trust::PinnedDemo, None) => key(&a.key),
                                (Trust::Untrusted, Some(t)) => {
                                    t.addresses.get(index as usize) == Some(&a.key)
                                }
                                _ => false,
                            },
                        "Mismatched lookup provenance",
                    )?;
                }
            }
        }
        require(loaded.next().is_none(), "Unexpected loaded address")
    }
}

impl Instruction {
    fn validate(&self, review: &Review, span: &str) -> Result<(), String> {
        let program = self.program_id_index as usize;
        require(
            program > 0
                && review.static_accounts.get(program) == Some(&self.program_id)
                && printable(&self.program)
                && self
                    .account_indices
                    .iter()
                    .all(|&i| (i as usize) < review.accounts.len())
                && self.data_hex.len() % 2 == 0
                && span.ends_with(&self.data_hex)
                && self.account_indices.len() + self.data_hex.len() / 2 + 3 <= span.len() / 2,
            "Inconsistent instruction references",
        )?;
        let roles =
            |keys: &[&String]| {
                self.account_indices.len() == keys.len()
                    && self.account_indices.iter().zip(keys).all(|(&index, &k)| {
                        !k.is_empty() && review.accounts[index as usize].key == *k
                    })
            };
        let is = |label: &str, id: &str| self.program == label && self.program_id == id;
        let token = || is("SPL Token", "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
        let compute = || {
            self.account_indices.is_empty()
                && is(
                    "Compute Budget",
                    "ComputeBudget111111111111111111111111111111",
                )
        };
        let valid = match &self.effect {
            Effect::SolTransfer {
                source,
                destination,
                lamports,
                display_amount,
                self_transfer,
            } => {
                is("System Program", "11111111111111111111111111111111")
                    && self.data_hex.len() == 24
                    && roles(&[source, destination])
                    && (source == destination) == *self_transfer
                    && decimal(lamports)
                    && display_amount
                        .strip_suffix(" SOL")
                        .is_some_and(|s| display(s, lamports, 9))
            }
            Effect::TokenTransfer {
                source,
                destination,
                authority,
                amount,
                display_amount,
                self_transfer,
            } => {
                token()
                    && self.data_hex.len() == 18
                    && roles(&[source, destination, authority])
                    && (source == destination) == *self_transfer
                    && decimal(amount)
                    && display_amount.strip_suffix(" raw units") == Some(amount.as_str())
            }
            Effect::TokenTransferChecked {
                source,
                destination,
                authority,
                mint,
                amount,
                display_amount,
                self_transfer,
                decimals,
            } => {
                token()
                    && self.data_hex.len() == 20
                    && roles(&[source, mint, destination, authority])
                    && (source == destination) == *self_transfer
                    && decimal(amount)
                    && display(display_amount, amount, *decimals as usize)
            }
            Effect::ComputeUnitLimit { .. } => compute() && self.data_hex.len() == 10,
            Effect::ComputeUnitPrice { micro_lamports } => {
                compute() && self.data_hex.len() == 18 && decimal(micro_lamports)
            }
            Effect::Unsupported { reason } => printable(reason),
        };
        require(valid, "Malformed instruction review")
    }
}
