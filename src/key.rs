use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{app::App, browser::Browser};

pub fn key_event(browser: &mut Browser, app: &mut App, key_event: KeyEvent) {
    if app.is_audio_mode() {
        match key_event.code {
            //オーディオモード
            KeyCode::Char('h') => {}
            KeyCode::Char('j') => {}
            KeyCode::Char('k') => {}
            KeyCode::Char('l') => {}
            KeyCode::Char('a') => app.enter_audio_mode(),

            _ => {}
        }
    } else {
        match key_event.code {
            //オーディオモード切替
            KeyCode::Char('a') => app.enter_audio_mode(),

            //--------------------プレーヤー側の操作
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('Q') => app.quit(),
            KeyCode::Char('c') | KeyCode::Char('C')
                if key_event.modifiers == KeyModifiers::CONTROL =>
            {
                app.quit()
            }
            KeyCode::Char(' ') => app.pause(),
            KeyCode::Char('b') => app.abandon(),
            KeyCode::Char('p') => app.incre_volume(),
            KeyCode::Char('n') => app.lower_volume(),

            //---------------------エクスプローラー側の操作
            KeyCode::Char('h') => browser.back_dir(),
            KeyCode::Char('j') => browser.down_select(),
            KeyCode::Char('k') => browser.up_select(),
            KeyCode::Char('l') | KeyCode::Enter => browser.selected(app),
            KeyCode::Char('s') => browser.change_sort(app),

            _ => {}
        };
    }
}
