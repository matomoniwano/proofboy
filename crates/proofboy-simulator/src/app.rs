use crate::pages::{paginate, Page, Tone};
use crate::session::{Button, MockSigningBackend, Session, SigningBackend, Step};
use proofboy_bridge::{read_request, Request};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub struct Source {
    pub label: String,
    category: String,
    path: PathBuf,
}

impl Source {
    pub fn file(path: PathBuf) -> Self {
        Self {
            label: "External request".into(),
            category: "file".into(),
            path,
        }
    }

    pub fn request(&self) -> Result<Request, String> {
        if !self.path.is_file() {
            return Err("Request file unavailable".into());
        }
        let file = fs::File::open(&self.path).map_err(|_| "Cannot read request")?;
        read_request(file)
    }

    pub fn fixtures() -> Result<Vec<Self>, String> {
        let dir = proofboy_bridge::portable_directory()
            .map(|d| d.join("fixtures"))
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures"));
        let mut sources = vec![];
        for category in ["valid", "adversarial", "invalid"] {
            let mut entries = vec![];
            for item in fs::read_dir(dir.join(category)).map_err(|_| "Fixtures unavailable")? {
                let path = item.map_err(|_| "Cannot list fixtures")?.path();
                if path.extension().is_none_or(|s| s != "json") {
                    continue;
                }
                let Some(name) = path.file_stem().and_then(|s| s.to_str()) else {
                    continue;
                };
                if (1..=64).contains(&name.len())
                    && name
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))
                {
                    entries.push(Self {
                        label: name.into(),
                        category: category.into(),
                        path,
                    });
                }
            }
            entries.sort_by_key(|s| (s.label != "legacy-sol-transfer", s.label.clone()));
            sources.extend(entries);
        }
        if sources.is_empty() {
            return Err("No demo fixtures".into());
        }
        Ok(sources)
    }
}

enum Screen {
    Boot,
    Modes { wallet: bool },
    Home,
    Review(Box<Session>),
    Result(Vec<Page>, usize),
}

pub struct View {
    pub page: Page,
    pub number: usize,
    pub total: usize,
    pub controls: &'static str,
    pub blocked: bool,
}

pub struct App {
    sources: Vec<Source>,
    selected: usize,
    screen: Screen,
    backend: MockSigningBackend,
}

impl App {
    pub fn new(sources: Vec<Source>, selected: usize, open: bool) -> Self {
        let mut app = Self {
            sources,
            selected,
            screen: Screen::Boot,
            backend: MockSigningBackend::default(),
        };
        if open {
            app.open()
        }
        app
    }

    fn open(&mut self) {
        self.screen = match self.sources[self.selected]
            .request()
            .and_then(Session::open)
        {
            Ok(session) => Screen::Review(Box::new(session)),
            Err(error) => Screen::Result(paginate("APPROVAL BLOCKED", Tone::Block, &error), 0),
        };
    }

    pub fn view(&self) -> View {
        let mut blocked = false;
        let (page, number, total, controls) = match &self.screen {
            Screen::Boot => (Page::new("POWER ON", Tone::Good,
                "  ####  ####\n  #   # #   #   PROOFBOY\n  ####  ####    SOLANA\n  #     #   #\n  #     ####\n\n  No keys / offline review"),
                0, 0, "Esc Exit          Enter Start"),
            Screen::Modes { wallet } => {
                let choices = if *wallet { "> Wallet review\n  Game slot" } else { "  Wallet review\n> Game slot" };
                (Page::new("SELECT MODE", Tone::Normal,
                    &format!("\n{choices}\n\nWallet: simulated only\nGame: hardware deferred")),
                    0, 0, "Arrows Choose        Z Select")
            }
            Screen::Home => {
                let source = &self.sources[self.selected];
                let label = source.label.as_bytes().chunks(32)
                    .map(|s| String::from_utf8_lossy(s)).collect::<Vec<_>>().join("\n");
                (Page::new("WALLET HOME", Tone::Normal,
                    &format!("Choose request / {}\n\n{label}\n\nArrows: browse\nTab: next category",
                        source.category)),
                    self.selected + 1, self.sources.len(), "Esc Exit             Z Review")
            }
            Screen::Review(session) => {
                blocked = session.blocked();
                session.screen()
            }
            Screen::Result(pages, n) => (
                pages[*n].clone(), *n + 1, pages.len(),
                if pages.len() > 1 { "X Home   < Back        Z Next" } else { "Z Home               Esc Exit" }
            ),
        };
        View {
            blocked: blocked || page.tone == Tone::Block,
            page,
            number,
            total,
            controls,
        }
    }

    /// Return true to leave the terminal.
    pub fn press(&mut self, button: Button) -> bool {
        use Button::*;
        match &mut self.screen {
            Screen::Boot => match button {
                Cancel | B => return true,
                A | Start => self.screen = Screen::Modes { wallet: true },
                _ => {}
            },
            Screen::Modes { wallet } => match button {
                Cancel | B => self.screen = Screen::Boot,
                Next | Back | Select => *wallet = !*wallet,
                A | Start if *wallet => self.screen = Screen::Home,
                A | Start => {
                    self.screen = Screen::Result(
                        vec![Page::new("GAME SLOT", Tone::Warn,
                    "Gaming hardware is outside\nthe wallet demo.\n\nReturning to wallet home.")],
                        0,
                    )
                }
            },
            Screen::Home => {
                let count = self.sources.len();
                match button {
                    Cancel => return true,
                    B => self.screen = Screen::Modes { wallet: true },
                    Next => self.selected = (self.selected + 1) % count,
                    Back => self.selected = (self.selected + count - 1) % count,
                    Select => {
                        let here = &self.sources[self.selected].category;
                        self.selected = (1..count)
                            .map(|n| (self.selected + n) % count)
                            .find(|&i| self.sources[i].category != *here)
                            .unwrap_or(0);
                    }
                    A | Start => self.open(),
                }
            }
            Screen::Review(session) => {
                let current = self.sources[self.selected].request().ok();
                self.screen = match session.press(button, current.as_ref()) {
                    Step::Continue => return false,
                    Step::Cancelled => Screen::Home,
                    Step::Rejected => Screen::Result(
                        vec![Page::new(
                            "REJECTED",
                            Tone::Warn,
                            "Request dismissed.\n\nNo approval recorded.",
                        )],
                        0,
                    ),
                    Step::Approved(event) => {
                        Screen::Result(self.backend.sign_reviewed_message(*event), 0)
                    }
                    Step::Invalidated => Screen::Result(
                        vec![Page::new(
                            "REVIEW INVALIDATED",
                            Tone::Block,
                            "Request changed or vanished.\n\nStart a new review.",
                        )],
                        0,
                    ),
                };
            }
            Screen::Result(pages, n) => match button {
                Cancel => return true,
                Back | Select => *n = n.saturating_sub(1),
                A | Start | Next if *n + 1 < pages.len() => *n += 1,
                _ => self.screen = Screen::Home,
            },
        }
        false
    }
}
