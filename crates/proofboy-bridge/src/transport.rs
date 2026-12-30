use crate::{Request, Response};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub const REQUEST_LIMIT: usize = 65_536;
pub const RESPONSE_LIMIT: usize = 1_048_576;
const TIMEOUT: Duration = Duration::from_secs(10);

pub fn read_request(reader: impl Read) -> Result<Request, String> {
    let bytes = bounded_read(reader, REQUEST_LIMIT)?;
    let req: Request = serde_json::from_slice(&bytes).map_err(|_| "Malformed review request")?;
    req.validate()?;
    Ok(req)
}

fn bounded_read(reader: impl Read, limit: usize) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    reader
        .take((limit + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| "Failed to read review data")?;
    if bytes.len() > limit {
        return Err("Frame exceeds byte limit".into());
    }
    Ok(bytes)
}

fn exchange(path: &Path, request: &[u8]) -> Result<Vec<u8>, String> {
    // Each invocation owns fresh pipes. No child is reused across sessions.
    let mut child = Command::new(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| "Cannot start Lean. Run lake build in lean/ first.")?;
    let mut stdin = child.stdin.take().ok_or("Lean stdin unavailable")?;
    let stdout = child.stdout.take().ok_or("Lean stdout unavailable")?;
    let deadline = Instant::now() + TIMEOUT;
    let input = request.to_vec();
    // Drain and feed concurrently. A full or stalled pipe must not bypass the deadline.
    let writer = thread::spawn(move || stdin.write_all(&input));
    let reader = thread::spawn(move || bounded_read(stdout, RESPONSE_LIMIT));
    let result = loop {
        match child.try_wait() {
            Ok(Some(status)) if !status.success() => break Err("Lean failed"),
            Ok(Some(_)) if writer.is_finished() && reader.is_finished() => break Ok(()),
            Err(_) => break Err("Lost Lean process"),
            _ if Instant::now() >= deadline => break Err("Lean timed out"),
            _ => thread::sleep(Duration::from_millis(2)),
        }
    };
    if let Err(reason) = result {
        let _ = child.kill();
        let _ = child.wait();
        return Err(reason.into());
    }
    writer
        .join()
        .map_err(|_| "Lean writer failed")?
        .map_err(|_| "Lean input not delivered")?;
    reader.join().map_err(|_| "Lean reader failed")?
}

/// A portable distribution is selected explicitly by a marker in the
/// executable's own directory. Never look for a parser on PATH or in the cwd.
pub fn portable_directory() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let dir = exe.parent()?;
    dir.join("proofboy-demo.txt")
        .is_file()
        .then(|| dir.to_owned())
}

pub fn review(req: &Request) -> Result<Response, String> {
    let dir = portable_directory().unwrap_or_else(|| {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lean/.lake/build/bin")
    });
    let path = dir.join(format!("proofboy{}", std::env::consts::EXE_SUFFIX));
    review_with(req, &path)
}

fn review_with(req: &Request, path: &Path) -> Result<Response, String> {
    req.validate()?;
    let mut bytes = serde_json::to_vec(req).map_err(|_| "Cannot encode request")?;
    bytes.push(b'\n');
    if bytes.len() > REQUEST_LIMIT {
        return Err("Encoded request exceeds byte limit".into());
    }
    let response = exchange(path, &bytes)?;
    decode_response(req, &response)
}

pub(crate) fn decode_response(req: &Request, frame: &[u8]) -> Result<Response, String> {
    if frame.len() > RESPONSE_LIMIT {
        return Err("Oversized Lean response".into());
    }
    let response: Response =
        serde_json::from_slice(frame).map_err(|_| "Malformed Lean response")?;
    response.validate(req)?;
    Ok(response)
}

/// Adapter for the SDK comparison harness. A parsed rejection is a valid response.
pub fn run_json(request: &serde_json::Value) -> Result<serde_json::Value, String> {
    let req = serde_json::from_value(request.clone()).map_err(|_| "Invalid request shape")?;
    serde_json::to_value(review(&req)?).map_err(|_| "Cannot encode response".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::request;

    #[test]
    fn unavailable_process_never_grants_approval() {
        assert!(review_with(&request(), Path::new("./missing/lean-bin")).is_err());
    }

    #[test]
    fn frames_are_capped_before_decoding() {
        assert!(read_request(std::io::repeat(0)).is_err());
        assert!(decode_response(&request(), &vec![0; RESPONSE_LIMIT + 1]).is_err());
    }
}
