//! SDK interoperability and deterministic fixtures. Never linked into the simulator.
#![forbid(unsafe_code)]

mod cases;
pub mod sdk;

use serde_json::Value;
use std::{
    fmt::Write,
    fs, io,
    path::{Path, PathBuf},
};

pub use cases::corpus;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Eligible,
    Blocked,
    Invalid,
    TransportError,
}

pub struct Case {
    pub category: &'static str,
    pub name: &'static str,
    pub expected: Outcome,
    pub request: Value,
    pub description: &'static str,
}

pub fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

impl Case {
    pub fn path(&self) -> PathBuf {
        fixture_dir()
            .join(self.category)
            .join(format!("{}.json", self.name))
    }

    pub fn render(&self) -> String {
        format!("{}\n", serde_json::to_string_pretty(&self.request).unwrap())
    }
}

/// Produce exactly the known paths, leaving any local, user-added fixtures intact.
pub fn generate() -> io::Result<usize> {
    let cases = corpus();
    let mut index = String::from(
        "# ProofBoy fixture catalog\n\n\
         Regenerate from the repository root with `cargo run -p proofboy-fixtures`. \
         The SDK compiles the instructions, orders accounts and serializes the messages \
         and envelopes. Negative cases modify those inputs or their transport fields.\n\n\
         These are synthetic requests. No account state, signatures, balances, \
         token ownership or blockhash freshness have been verified. Even eligible \
         examples can fail during execution. A blocked request has an inspectable \
         review, an invalid request fails parsing or validation, and a transport error \
         fails before review.\n\n\
         | Request | Expected | Purpose |\n|---|---|---|\n",
    );
    for case in &cases {
        let path = case.path();
        fs::create_dir_all(fixture_dir().join(case.category))?;
        fs::write(path, case.render())?;
        writeln!(
            index,
            "| [{}]({}/{}.json) | {:?} | {} |",
            case.name, case.category, case.name, case.expected, case.description
        )
        .unwrap();
    }
    fs::write(fixture_dir().join("README.md"), index)?;
    Ok(cases.len())
}
