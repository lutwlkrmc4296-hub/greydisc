//panic_hookやraw_modeなどのスレッドを立てる。
//処理のラッピングもここに書く。

//use
use std::{io, panic};

use color_eyre::Result;

use ratatui::crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};

pub type CrosstermTerminal = ratatui::Terminal<ratatui::backend::CrosstermBackend<std::io::Stderr>>;

use crate::{app::App, browser::Browser, event::EventHandler, ui::UI};

//----------------------------------------------

pub struct Tui {
    terminal: CrosstermTerminal,
    pub events: EventHandler,
}

//ほとんどチュートリアルそのまま
impl Tui {
    pub fn new(terminal: CrosstermTerminal, events: EventHandler) -> Self {
        Self { terminal, events }
    }

    //panic_hookのスレッドとかをここで作る。
    pub fn enter(&mut self) -> Result<()> {
        terminal::enable_raw_mode()?;
        execute!(io::stderr(), EnterAlternateScreen, EnableMouseCapture)?;

        let panic_hook = panic::take_hook();
        panic::set_hook(Box::new(move |panic| {
            Self::reset().expect("failed to reset the terminal");
            panic_hook(panic);
        }));

        self.terminal.hide_cursor()?;
        self.terminal.clear()?;
        Ok(())
    }

    fn reset() -> Result<()> {
        terminal::disable_raw_mode()?;
        execute!(io::stderr(), LeaveAlternateScreen, DisableMouseCapture)?;
        Ok(())
    }

    //qとか押してアプリ閉じるときの処理
    pub fn exit(&mut self) -> Result<()> {
        Self::reset()?;
        self.terminal.show_cursor()?;
        Ok(())
    }

    //terminal.drawをラッピング。
    pub fn draw(&mut self, browser: &mut Browser, app: &mut App) -> Result<()> {
        self.terminal.draw(|frame| {
            let ui = UI::new(frame);

            ui.render(browser, app, frame);
        })?;
        Ok(())
    }
}

impl Drop for Tui {
    fn drop(&mut self) {
        let _ = Self::reset();
    }
}
