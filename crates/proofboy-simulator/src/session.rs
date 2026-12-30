//! Session transitions own the only constructor of an approval token.
use crate::pages::{self, Page, Tone};
use proofboy_bridge::{Account, Request, Response};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Button {
    Next,
    Back,
    A,
    B,
    Start,
    Select,
    Cancel,
}

/// This type cannot be constructed by a transport message. The entire context
/// binds the review. Only message_bytes would be passed to a future signer.
pub struct ApprovedReview {
    context: Request,
    policy: u8,
    accounts: Vec<Account>,
    message_bytes: Vec<u8>,
}

pub trait SigningBackend {
    fn sign_reviewed_message(&mut self, approved: ApprovedReview) -> Vec<Page>;
}

#[derive(Default)]
pub struct MockSigningBackend {
    last_event: Option<ApprovedReview>,
}

impl SigningBackend for MockSigningBackend {
    fn sign_reviewed_message(&mut self, approved: ApprovedReview) -> Vec<Page> {
        let mut receipt = vec![Page::new("DEMO APPROVED", Tone::Good,
            &format!("Approval event recorded.\nNo signature or broadcast.\n\n{} message bytes\n{} accounts / policy {}\n{}\n\nNext: inspect original bytes",
                approved.message_bytes.len(), approved.accounts.len(), approved.policy, approved.context.request_id))];
        receipt.extend(pages::paginate(
            "MESSAGE / HEX",
            Tone::Normal,
            &hex::encode(&approved.message_bytes),
        ));
        // Keep just the last event. There is no replay or signing API for it.
        self.last_event = Some(approved);
        receipt
    }
}

pub enum Step {
    Continue,
    Cancelled,
    Rejected,
    Approved(Box<ApprovedReview>),
    Invalidated,
}

#[derive(PartialEq, Eq)]
enum Phase {
    Reading,
    Armed,
    Closed,
}

pub struct Session {
    original: Request,
    context: Request,
    pages: Vec<Page>,
    position: usize,
    phase: Phase,
    eligible: bool,
    policy: u8,
    accounts: Vec<Account>,
    message: Vec<u8>,
}

impl Session {
    pub fn open(original: Request) -> Result<Self, String> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let serial = NEXT
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| "Session IDs exhausted")?;
        let mut context = original.clone();
        context.request_id = format!("demo-{}-{serial}", std::process::id());
        let r = match proofboy_bridge::review(&context)? {
            Response::Ok(r) => r,
            Response::Error(f) => {
                let e = f.error;
                return Err(format!(
                    "{}\n{} at byte {}\n{}\nExpected {} / actual {}",
                    e.code, e.field, e.offset, e.message, e.expected, e.actual
                ));
            }
        };
        // The bridge already checked that Lean's echoed message is exactly
        // this suffix of the original input, including any version prefix.
        let payload = hex::decode(&context.payload).map_err(|_| "Invalid input")?;
        let message = payload
            .get(r.message_offset..)
            .ok_or("Bad message offset")?
            .to_vec();
        Ok(Self {
            original,
            context,
            pages: pages::build(&r),
            position: 0,
            phase: Phase::Reading,
            eligible: r.approval_eligible,
            policy: r.policy_version,
            accounts: r.accounts,
            message,
        })
    }

    pub fn pages(&self) -> &[Page] {
        &self.pages
    }
    pub fn blocked(&self) -> bool {
        !self.eligible
    }

    pub fn screen(&self) -> (Page, usize, usize, &'static str) {
        let (page, controls) = if self.phase == Phase::Armed {
            (Page::new("CONFIRM DEMO", Tone::Good,
                "Authorize ONLY the\nreviewed message?\n\nPress Z to confirm.\nLeft disarms.\nX rejects."),
                "X Reject             Z Confirm")
        } else {
            let controls = if self.position + 1 < self.pages.len() {
                "X Reject   < Back       Z Next"
            } else if self.eligible {
                "X Reject   < Back    Enter Arm"
            } else {
                "X Reject                < Back"
            };
            (self.pages[self.position].clone(), controls)
        };
        (page, self.position + 1, self.pages.len(), controls)
    }

    /// Re-read and compare the entire input snapshot on every physical step.
    /// Missing, malformed or replaced inputs irreversibly close this session.
    pub fn press(&mut self, button: Button, current: Option<&Request>) -> Step {
        use Button::*;
        if self.phase == Phase::Closed {
            return Step::Invalidated;
        }
        if matches!(button, B | Cancel) {
            self.phase = Phase::Closed;
            return if button == B {
                Step::Rejected
            } else {
                Step::Cancelled
            };
        }
        if current != Some(&self.original) {
            self.phase = Phase::Closed;
            return Step::Invalidated;
        }
        let last = self.position + 1 == self.pages.len();
        if self.phase == Phase::Armed {
            if button == A && self.eligible && last {
                self.phase = Phase::Closed;
                return Step::Approved(Box::new(ApprovedReview {
                    context: self.context.clone(),
                    message_bytes: std::mem::take(&mut self.message),
                    policy: self.policy,
                    accounts: std::mem::take(&mut self.accounts),
                }));
            }
            if matches!(button, Back | Select) {
                self.phase = Phase::Reading;
            }
        } else {
            match button {
                A | Next if !last => self.position += 1,
                Back | Select => self.position = self.position.saturating_sub(1),
                Start if last && self.eligible => self.phase = Phase::Armed,
                _ => {}
            }
        }
        Step::Continue
    }
}
