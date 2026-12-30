#![forbid(unsafe_code)]

fn main() -> std::io::Result<()> {
    let count = proofboy_reference::generate()?;
    println!("Wrote {count} reproducible ProofBoy requests and fixtures/README.md.");
    Ok(())
}
