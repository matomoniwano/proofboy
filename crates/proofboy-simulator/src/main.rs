#![forbid(unsafe_code)]

mod app;
mod display;
mod pages;
mod session;

use app::{App, Source};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use session::{Button, Session};
use std::{
    env,
    io::{self, IsTerminal, Write},
    process::ExitCode,
};

const HELP: &str = "proofboy-simulator [--fixture NAME | --file REQUEST.json] [--dump]
Z advances, X rejects, arrows navigate, Tab selects, Esc cancels.
On the final page press Enter to arm, then Z to simulate approval.
--dump prints mandatory pages only. No real signatures or network access.";

fn interact(terminal: &mut ratatui::DefaultTerminal, mut app: App) -> io::Result<()> {
    loop {
        let view = app.view();
        let mut visible = false;
        terminal.draw(|f| visible = display::draw(f, &view))?;
        let Event::Key(k) = event::read()? else {
            continue;
        };
        if k.kind != KeyEventKind::Press {
            continue;
        }
        if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c') {
            return Ok(());
        }
        let button = match k.code {
            KeyCode::Up | KeyCode::Left => Button::Back,
            KeyCode::Down | KeyCode::Right => Button::Next,
            KeyCode::Char('z' | 'Z') => Button::A,
            KeyCode::Char('x' | 'X') => Button::B,
            KeyCode::Enter => Button::Start,
            KeyCode::Tab => Button::Select,
            KeyCode::Esc => Button::Cancel,
            _ => continue,
        };
        if (visible || matches!(button, Button::Cancel | Button::B)) && app.press(button) {
            return Ok(());
        }
    }
}

fn dump(source: &Source) -> Result<(), String> {
    let session = Session::open(source.request()?)?;
    let state = if session.blocked() {
        "APPROVAL BLOCKED"
    } else {
        "REVIEW REQUIRED"
    };
    let mut out = io::stdout().lock();
    for (n, page) in session.pages().iter().enumerate() {
        writeln!(
            out,
            "[DEMO | {state} | {}/{}] {}\n{}\n",
            n + 1,
            session.pages().len(),
            page.title,
            page.lines.join("\n")
        )
        .map_err(|_| "Output unavailable")?;
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let mut args = env::args_os().skip(1);
    let mut file = None;
    let mut fixture = None;
    let mut transcript = false;
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--dump") => transcript = true,
            Some("--file") if file.is_none() && fixture.is_none() => {
                file = Some(args.next().ok_or(HELP)?);
            }
            Some("--fixture") if file.is_none() && fixture.is_none() => {
                fixture = Some(args.next().and_then(|s| s.into_string().ok()).ok_or(HELP)?);
            }
            Some("--help" | "-h") => {
                println!("{HELP}");
                return Ok(());
            }
            _ => return Err(HELP.into()),
        }
    }
    let direct = file.is_some() || fixture.is_some();
    let sources = match file {
        Some(path) => vec![Source::file(path.into())],
        None => Source::fixtures()?,
    };
    let selected = match fixture {
        Some(name) => sources
            .iter()
            .position(|s| s.label == name)
            .ok_or("Unknown fixture")?,
        None => 0,
    };
    if transcript {
        return dump(&sources[selected]);
    }
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err("Use an interactive terminal or pass --dump".into());
    }
    let app = App::new(sources, selected, direct);
    let mut terminal = ratatui::try_init().map_err(|_| "Cannot initialize terminal")?;
    let result = interact(&mut terminal, app);
    ratatui::restore();
    result.map_err(|_| "Terminal unavailable".into())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("DEMO / APPROVAL BLOCKED\n{e}");
            ExitCode::FAILURE
        }
    }
}
