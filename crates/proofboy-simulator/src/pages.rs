//! Build a bounded sequence of mandatory display pages from the Lean review.
//! No titles, amounts or recipient roles are inferred from transaction bytes.
use proofboy_bridge::{Account, Effect, Instruction, Review, Trust};

pub const WIDTH: usize = 32;
pub const HEIGHT: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tone {
    Normal,
    Good,
    Warn,
    Block,
}

#[derive(Debug, Clone)]
pub struct Page {
    pub title: String,
    pub tone: Tone,
    pub lines: Vec<String>,
}

impl Page {
    pub fn new(title: &str, tone: Tone, body: &str) -> Self {
        Self {
            title: title.to_owned(),
            tone,
            lines: body.lines().map(str::to_owned).collect(),
        }
    }
}

/// All input strings have passed the bridge's printable-ASCII checks or are
/// local labels. Preserve every digit of long amounts and raw hex across pages.
pub fn paginate(title: &str, tone: Tone, body: &str) -> Vec<Page> {
    let mut lines = Vec::new();
    for mut line in body.split('\n') {
        while line.len() > WIDTH {
            let n = line[..WIDTH].rfind(' ').filter(|n| *n > 0).unwrap_or(WIDTH);
            lines.push(line[..n].to_owned());
            line = line[n..].trim_start_matches(' ');
        }
        lines.push(line.to_owned());
    }
    lines
        .chunks(HEIGHT)
        .map(|part| Page {
            title: title.to_owned(),
            tone,
            lines: part.to_vec(),
        })
        .collect()
}

fn segments(key: &str) -> String {
    if key.is_empty() {
        return "UNRESOLVED".into();
    }
    key.as_bytes()
        .chunks(11)
        .map(|s| String::from_utf8_lossy(s))
        .collect::<Vec<_>>()
        .join("\n")
}

fn flags(a: &Account) -> String {
    format!(
        "{} / {}",
        if a.signer { "Signer" } else { "Non-signer" },
        if a.writable { "Writable" } else { "Readonly" }
    )
}

fn provenance(trust: Trust) -> (&'static str, Tone) {
    match trust {
        Trust::StaticKey => ("Static", Tone::Normal),
        Trust::PinnedDemo => ("Pinned demo", Tone::Warn),
        Trust::Untrusted => ("UNTRUSTED HOST", Tone::Block),
        Trust::Unresolved => ("UNRESOLVED", Tone::Block),
    }
}

#[derive(Default)]
struct Deck(Vec<Page>);

impl Deck {
    fn push(&mut self, title: &str, tone: Tone, body: &str) {
        self.0.extend(paginate(title, tone, body));
    }

    fn address(&mut self, review: &Review, title: &str, ordinal: &str, key: &str) {
        let mut matching = review.accounts.iter().filter(|a| a.key == key);
        let (origin, tone) = match (matching.next(), matching.next()) {
            (Some(a), None) => provenance(a.trust),
            (Some(_), Some(_)) => ("AMBIGUOUS DUPLICATE", Tone::Block),
            _ => ("UNRESOLVED", Tone::Block),
        };
        self.push(
            title,
            tone,
            &format!(
                "{ordinal}\n{origin}\n\n{}\nCheck every character",
                segments(key)
            ),
        );
    }

    fn instruction(&mut self, r: &Review, ix: &Instruction) {
        use Tone::*;
        let order = format!("Instruction {} of {}", ix.index + 1, r.instruction_count);
        let header = format!("{order}\n{}\n", ix.program);
        match &ix.effect {
            Effect::SolTransfer {
                source,
                destination,
                lamports,
                display_amount,
                self_transfer,
            } => {
                let (title, tone) = if *self_transfer {
                    ("SELF-TRANSFER", Warn)
                } else {
                    ("SEND SOL", Normal)
                };
                self.push(
                    title,
                    tone,
                    &format!("{header}\n{display_amount}\n\nRaw lamports\n{lamports}"),
                );
                self.address(r, "VERIFY RECIPIENT", &order, destination);
                self.address(r, "VERIFY SOURCE", &order, source);
            }
            Effect::TokenTransfer {
                source,
                destination,
                authority,
                amount,
                display_amount,
                self_transfer,
            }
            | Effect::TokenTransferChecked {
                source,
                destination,
                authority,
                amount,
                display_amount,
                self_transfer,
                ..
            } => {
                let title = if *self_transfer {
                    "TOKEN SELF-TRANSFER"
                } else {
                    "TOKEN TRANSFER"
                };
                self.push(
                    title,
                    Warn,
                    &format!("{header}\n{display_amount}\n\nRaw units\n{amount}"),
                );
                if let Effect::TokenTransferChecked { mint, decimals, .. } = &ix.effect {
                    self.push("TRANSFER CHECKED", Warn,
                        &format!("{order}\n\nDecimals: {decimals}\nSupplied by instruction.\nChecked during execution.\nToken owners unknown."));
                    self.address(r, "TOKEN MINT", &order, mint);
                } else {
                    self.push("UNCHECKED TRANSFER", Warn,
                        &format!("{order}\n\nRaw units only.\nMint and decimals unknown.\nToken owners unknown."));
                }
                self.address(r, "TO TOKEN ACCOUNT", &order, destination);
                self.address(r, "FROM TOKEN ACCOUNT", &order, source);
                self.address(r, "TOKEN AUTHORITY", &order, authority);
            }
            Effect::ComputeUnitLimit { units } => self.push(
                "COMPUTE LIMIT",
                Normal,
                &format!("{header}\nRequested units\n{units}"),
            ),
            Effect::ComputeUnitPrice { micro_lamports } => self.push(
                "COMPUTE PRICE",
                Normal,
                &format!("{header}\nMicro-lamports per unit\n{micro_lamports}"),
            ),
            Effect::Unsupported { reason } => {
                self.push("APPROVAL BLOCKED", Block, &format!("{header}\n{reason}"))
            }
        }
        let tone = if matches!(ix.effect, Effect::Unsupported { .. }) {
            Block
        } else {
            Normal
        };
        self.push(
            "PROGRAM ID",
            tone,
            &format!(
                "{header}Account #{}\n{}\nBytes [{}..{})",
                ix.program_id_index,
                segments(&ix.program_id),
                ix.start,
                ix.stop
            ),
        );
        let mut refs = vec![order.clone(), "Requested permissions".to_string()];
        for &i in &ix.account_indices {
            refs.push(format!("#{i:<3}  {}", flags(&r.accounts[i as usize])));
        }
        if ix.account_indices.is_empty() {
            refs.push("No account operands".to_owned());
        }
        self.push("ACCOUNT REFERENCES", tone, &refs.join("\n"));
        self.push(
            "INSTRUCTION DATA",
            tone,
            &format!(
                "{order}\n{} bytes / hex\n\n{}",
                ix.data_hex.len() / 2,
                ix.data_hex
            ),
        );
    }
}

pub fn build(r: &Review) -> Vec<Page> {
    use Tone::*;
    let mut d = Deck::default();
    let (state, tone) = if r.approval_eligible {
        ("Review required", Normal)
    } else {
        ("APPROVAL BLOCKED", Block)
    };
    d.push("RECEIVED", tone, &format!(
        "{state}\n\nSolana / {} / {}\n{} bytes\nInstructions: {}\n\nNetwork label: {}\nHost supplied",
        r.version, r.input_type, r.consumed, r.instruction_count, r.cluster));
    d.push(
        "OVERVIEW",
        Normal,
        &format!(
            "Selected device signer\n{}\n\nRequired signers: {}\nUnverified signature slots: {}",
            segments(&r.selected_signer),
            r.header.required_signatures,
            r.signature_count
        ),
    );
    d.push(
        "RECENT BLOCKHASH",
        Warn,
        &format!("{}\n\nFreshness unknown", segments(&r.recent_blockhash)),
    );
    for ix in &r.instructions {
        d.instruction(r, ix);
    }
    for (index, a) in r.accounts.iter().enumerate() {
        let (origin, tone) = provenance(a.trust);
        let title = if index == 0 {
            "FEE PAYER"
        } else {
            "ACCOUNT PERMISSIONS"
        };
        d.push(
            title,
            tone,
            &format!(
                "#{index} / {origin}\nRequested permissions\n{}\n\n{}",
                flags(a),
                segments(&a.key)
            ),
        );
        if a.trust != Trust::StaticKey {
            d.push(
                "LOOKUP ORIGIN",
                tone,
                &format!(
                    "Account #{index} / {origin}\nTable index {}\n\n{}",
                    a.table_index,
                    segments(&a.table)
                ),
            );
        }
    }
    d.push("FEES", Warn, &format!(
        "Requested priority fee\nUpper bound / lamports\n{}\n\nTotal network fee unknown.\nExecution is not guaranteed.",
        r.priority_fee_lamports));
    for warning in &r.warnings {
        d.push("WARNING", Warn, warning);
    }
    for blocker in &r.blockers {
        d.push("APPROVAL BLOCKED", Block, blocker);
    }
    if r.approval_eligible {
        d.push("FINAL REVIEW", Good, "All pages reviewed.\n\nSimulate approval?\n\nPress Enter to arm.\n\nNo signature or broadcast.");
    } else {
        d.push(
            "APPROVAL BLOCKED",
            Block,
            "This request cannot be\napproved.\n\nGo back to inspect.\nPress X to reject.",
        );
    }
    d.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_key_can_be_reconstructed() {
        let a = "7xKp9mVCPzQqHfFKvkjJES7jSwCzTTVi4J7czwEuK2wQ";
        let b = a.replace("kjJ", "uk1");
        assert_ne!(segments(a), segments(&b));
        assert_eq!(segments(a).replace('\n', ""), a);
        assert_eq!(segments(a).lines().count(), 4);
    }

    #[test]
    fn extreme_precision_never_loses_digits() {
        let n = format!("0.{}1", "0".repeat(254));
        let pages = paginate("AMOUNT", Tone::Normal, &n);
        assert_eq!(pages.len(), 2);
        assert_eq!(
            pages
                .iter()
                .flat_map(|p| &p.lines)
                .cloned()
                .collect::<String>(),
            n
        );
    }
}
