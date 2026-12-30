//! One bounded, schema-checked Lean exchange per review.
#![forbid(unsafe_code)]

mod protocol;
mod transport;
mod validation;

pub use protocol::*;
pub use transport::{
    portable_directory, read_request, review, run_json, REQUEST_LIMIT, RESPONSE_LIMIT,
};

#[cfg(test)]
mod tests;
