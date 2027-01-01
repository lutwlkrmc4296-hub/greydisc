//modules
pub mod app;
pub mod browser;
pub mod command;
pub mod event;
pub mod key;
pub mod tui;
pub mod ui;

//------------------------------------
//use crates

use color_eyre::Result;
use ratatui::{Terminal, backend::CrosstermBackend};

//use other files
use app::App;
use browser::Browser;
use command::Command;
use event::{Event, EventHandler};
use tui::Tui;

const TICK_RATE: u64 = 200;

fn main() -> Result<()> {
    color_eyre::install()?;

    //construct App struct
    let mut app = App::new()?;
    let mut browser = Browser::new();
    let mut command = Command::default();

    app.display_message(&format!(
        "protocol: {:?}, font: {:?}",
        app.picker.protocol_type(),
        app.picker.font_size()
    ));

    //initialize struct
    let backend = CrosstermBackend::new(std::io::stderr());
    let terminal = Terminal::new(backend)?;
    let events = EventHandler::new(TICK_RATE);

    let mut tui = Tui::new(terminal, events);

    //ソートするタイミングがわからん
    //初期化するとき、更新するときにソートするかも

    //set panic_hook and raw_mode
    tui.enter()?;

    while !app.quit {
        let event = tui.events.next()?;
        match event {
            Event::Tick => app.tick(),
            Event::FadeTick => app.fade_tick(),
            Event::Key(key_event) => {
                key::key_event(&mut browser, &mut app, key_event, &mut command);
            }
            Event::Mouse(_) | Event::Resize(_, _) => {}
        }

        tui.draw(&mut browser, &mut app, &mut command)?;

        if app.player.empty() {
            if let Some(i) = app.playing_index
                && i >= app.playing_files.len() - 1
            {
                app.abandon();
            }

            if let Some(i) = app.playing_index {
                app.playing_index = Some(i + 1);
            }
            app.play();
        }
    }

    app.abandon();

    tui.exit()?;
    Ok(())
}
