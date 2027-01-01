use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{app::App, browser::Browser, command::Command};

pub fn key_event(browser: &mut Browser, app: &mut App, key_event: KeyEvent, command: &mut Command) {
    if !command.command_mode {
        match key_event.code {
            //--------------------プレーヤー側の操作
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => app.quit(),
            KeyCode::Char('c') | KeyCode::Char('C')
                if key_event.modifiers == KeyModifiers::CONTROL =>
            {
                app.quit()
            }
            KeyCode::Char(' ') => {
                if app.player.empty() {
                    app.play_one(browser);
                } else {
                    app.pause()
                }
            }
            KeyCode::Char('H') => app.back_sec(),
            KeyCode::Char('J') => app.next_track(),
            KeyCode::Char('K') => app.prev_track(),
            KeyCode::Char('L') => app.skip_sec(),
            KeyCode::Char('b') => app.abandon(),
            KeyCode::Char('p') => app.incre_volume(),
            KeyCode::Char('n') => app.lower_volume(),

            //---------------------エクスプローラー側の操作
            KeyCode::Char('h') => browser.back_dir(),
            KeyCode::Char('j') => browser.down_select(),
            KeyCode::Char('k') => browser.up_select(),
            KeyCode::Char('l') | KeyCode::Enter => browser.selected(app),
            KeyCode::Char('s') => browser.change_sort(app),

            KeyCode::Char(':') => {
                command.input.clear();
                command.command_mode = true;
            }
            _ => {}
        };
    } else {
        command.input(key_event);
    }
}
