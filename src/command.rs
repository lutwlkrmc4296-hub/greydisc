use ratatui::crossterm::event::{KeyCode, KeyEvent};

#[derive(Default)]
pub struct Command {
    pub command_mode: bool,
    pub input: String,
}

impl Command {
    pub fn input(&mut self, key_event: KeyEvent) {
        self.command_mode = true;

        match key_event.code {
            KeyCode::Char(c) => self.input.push(c),
            KeyCode::Backspace => {
                self.input.pop();
            }
            KeyCode::Enter => {
                self.command_mode = false;
            }
            _ => {}
        }
    }
}
