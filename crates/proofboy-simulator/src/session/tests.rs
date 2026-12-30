//! These tests drive the real Lean subprocess and the same ratatui renderer
//! used by the interactive simulator. Build the Lean package first.
use super::*;
use crate::{
    app::{App, Source, View},
    display,
};
use ratatui::{backend::TestBackend, Terminal};

fn source(name: &str) -> Source {
    Source::fixtures()
        .unwrap()
        .into_iter()
        .find(|s| s.label == name)
        .unwrap()
}

fn fixture(name: &str) -> Request {
    source(name).request().unwrap()
}

fn lcd(view: &View) -> String {
    let mut terminal = Terminal::new(TestBackend::new(display::COLUMNS, display::ROWS)).unwrap();
    terminal
        .draw(|f| assert!(display::draw(f, view), "{}", view.page.title))
        .unwrap();
    let buffer = terminal.backend().buffer();
    let text = |y| (6..38).map(|x| buffer[(x, y)].symbol()).collect::<String>();
    let brand = (4..40).map(|x| buffer[(x, 1)].symbol()).collect::<String>();
    assert!(brand.contains("DEMO"));
    assert_eq!(brand.contains("BLOCKED"), view.blocked);
    (4..16)
        .map(|y| text(y).trim_end().to_owned())
        .collect::<Vec<_>>()
        .join("\n")
}

fn reach_final(session: &mut Session, req: &Request) {
    for index in 0..session.pages.len() - 1 {
        assert_eq!(session.position, index);
        assert!(matches!(
            session.press(Button::Next, Some(req)),
            Step::Continue
        ));
        assert!(session.phase == Phase::Reading);
    }
}

#[test]
fn golden_send_and_recipient_pages() {
    let mut app = App::new(vec![source("legacy-sol-transfer")], 0, true);
    for _ in 0..3 {
        app.press(Button::Next);
    }
    assert_eq!(
        lcd(&app.view()),
        "SEND SOL                    4/17
────────────────────────────────
Instruction 1 of 1
System Program

1.25 SOL

Raw lamports
1250000000

────────────────────────────────
X Reject   < Back       Z Next"
    );
    app.press(Button::A);
    let shown = lcd(&app.view());
    assert_eq!(
        shown,
        "VERIFY RECIPIENT            5/17
────────────────────────────────
Instruction 1 of 1
Static

8qbHbw2BbbT
HBW1sbeqakY
XVKRQM8Ne7p
LK7m6CVfeR
Check every character
────────────────────────────────
X Reject   < Back       Z Next"
    );
    assert_eq!(
        shown.lines().skip(5).take(4).collect::<String>(),
        "8qbHbw2BbbTHBW1sbeqakYXVKRQM8Ne7pLK7m6CVfeR"
    );
}

#[test]
fn truncated_terminal_freezes_review() {
    let app = App::new(vec![source("legacy-sol-transfer")], 0, true);
    for (w, h) in [(43, 23), (44, 22)] {
        let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
        terminal
            .draw(|f| assert!(!display::draw(f, &app.view())))
            .unwrap();
    }
}

#[test]
fn boot_navigation_rejection_cancel_and_restart() {
    use Button::*;
    let mut app = App::new(vec![source("legacy-sol-transfer")], 0, false);
    for (title, button) in [
        ("POWER ON", Start),
        ("SELECT MODE", A),
        ("WALLET HOME", A),
        ("RECEIVED", Next),
        ("OVERVIEW", Back),
        ("RECEIVED", B),
        ("REJECTED", A),
        ("WALLET HOME", A),
        ("RECEIVED", Cancel),
        ("WALLET HOME", Start),
        ("RECEIVED", Back),
    ] {
        let view = app.view();
        assert_eq!(view.page.title, title);
        lcd(&view);
        assert!(!app.press(button));
    }
}

#[test]
fn every_page_is_mandatory_and_approval_is_one_shot() {
    use Button::*;
    for name in [
        "legacy-sol-transfer",
        "legacy-message",
        "v0-multiple-lookups",
        "v0-message",
    ] {
        let req = fixture(name);
        let mut session = Session::open(req.clone()).unwrap();
        assert!(!session.blocked());
        let id = session.context.request_id.clone();
        assert_ne!(id, req.request_id);
        // Start is reserved for arming. Repeated navigation cannot arm.
        assert!(matches!(session.press(Start, Some(&req)), Step::Continue));
        assert_eq!(session.position, 0);
        reach_final(&mut session, &req);
        for button in [Next, Next, A, A, Start, Back, A, Start] {
            assert!(matches!(session.press(button, Some(&req)), Step::Continue));
        }
        let Step::Approved(event) = session.press(A, Some(&req)) else {
            panic!("expected approval")
        };
        let mut mock = MockSigningBackend::default();
        let pages = mock.sign_reviewed_message(*event);
        let recorded = mock.last_event.unwrap();
        let offset = if req.input_type == "transaction" {
            65
        } else {
            0
        };
        assert_eq!(
            recorded.message_bytes,
            hex::decode(&req.payload).unwrap()[offset..]
        );
        assert_eq!(recorded.message_bytes[0] == 0x80, name.starts_with("v0"));
        assert_eq!(
            pages[1..]
                .iter()
                .flat_map(|p| &p.lines)
                .cloned()
                .collect::<String>(),
            hex::encode(&recorded.message_bytes)
        );
        assert_eq!(recorded.context.request_id, id);
        assert_eq!(recorded.context.selected_signer, req.selected_signer);
        assert_eq!(recorded.context.cluster, req.cluster);
        assert_eq!(recorded.policy, 1);
        assert!(matches!(session.press(A, Some(&req)), Step::Invalidated));
    }
}

#[test]
fn replacement_before_confirmation_irreversibly_invalidates() {
    use Button::*;
    let req = fixture("legacy-sol-transfer");
    let mut changed_bytes = req.clone();
    changed_bytes.payload = fixture("replaced-payment").payload;
    assert_ne!(changed_bytes.payload, req.payload);
    let mut signer = req.clone();
    signer.selected_signer = fixture("different-signer").selected_signer;
    let mut network = req.clone();
    network.cluster = "localnet".into();
    let mut external = req.clone();
    external.lookup_tables = fixture("lookup-substitution").lookup_tables;
    for replacement in [
        Some(changed_bytes),
        Some(signer),
        Some(network),
        Some(external),
        None,
    ] {
        let mut s = Session::open(req.clone()).unwrap();
        reach_final(&mut s, &req);
        assert!(matches!(s.press(Start, Some(&req)), Step::Continue));
        assert!(matches!(
            s.press(A, replacement.as_ref()),
            Step::Invalidated
        ));
        assert!(matches!(s.press(A, Some(&req)), Step::Invalidated));
    }
}

#[test]
fn blocked_reviews_remain_marked_even_on_transfer_pages() {
    use Button::*;
    for name in [
        "malicious-hidden-instruction",
        "token-2022",
        "lookup-substitution",
        "unresolved-lookup",
    ] {
        let req = fixture(name);
        let mut s = Session::open(req.clone()).unwrap();
        assert!(s.blocked());
        if name == "malicious-hidden-instruction" {
            assert!(s.pages.iter().any(|p| p.title == "SEND SOL"));
            assert!(s
                .pages
                .iter()
                .any(|p| p.lines.iter().any(|l| l == "Instruction 2 of 2")));
        }
        reach_final(&mut s, &req);
        for button in [Start, A, A, Next, Start, A] {
            assert!(matches!(s.press(button, Some(&req)), Step::Continue));
            assert!(s.phase == Phase::Reading);
        }
        assert!(matches!(s.press(B, Some(&req)), Step::Rejected));
        assert!(matches!(s.press(A, Some(&req)), Step::Invalidated));
    }
}

#[test]
fn every_rendered_page_fits_including_blockers_and_255_decimals() {
    for name in [
        "malicious-hidden-instruction",
        "v0-multiple-lookups",
        "lookup-substitution",
        "compute-max",
        "spl-checked-max-decimals",
        "maximum-u64",
        "self-transfer",
    ] {
        let mut app = App::new(vec![source(name)], 0, true);
        let count = app.view().total;
        assert!(count > 1, "{name}");
        for i in 1..=count {
            let view = app.view();
            assert_eq!(view.number, i);
            if matches!(name, "malicious-hidden-instruction" | "lookup-substitution") {
                assert!(view.blocked);
            }
            lcd(&view);
            app.press(Button::Next);
        }
    }
}

#[test]
fn rejection_works_even_when_armed_and_invalid_input_cannot_open() {
    let req = fixture("legacy-sol-transfer");
    let mut s = Session::open(req.clone()).unwrap();
    reach_final(&mut s, &req);
    s.press(Button::Start, Some(&req));
    assert!(matches!(s.press(Button::B, Some(&req)), Step::Rejected));
    assert!(matches!(s.press(Button::A, Some(&req)), Step::Invalidated));
    assert!(Session::open(fixture("empty")).is_err());
    let mut app = App::new(vec![source("empty")], 0, true);
    assert!(app.view().blocked);
    app.press(Button::Start);
    assert_ne!(app.view().page.title, "DEMO APPROVED");
}
