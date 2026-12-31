//キー入力を受け付けるスレッドの作成
use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use color_eyre::Result;
use ratatui::crossterm::event::{self, Event as CrosstermEvent, KeyEvent, MouseEvent};

use crate::app::{FADE_DURATION_MILLIS, FADE_STEPS};

#[derive(Clone, Copy, Debug)]
pub enum Event {
    Tick,
    FadeTick,

    Key(KeyEvent),

    Mouse(MouseEvent),

    Resize(u16, u16),
}

pub struct EventHandler {
    #[allow(dead_code)]
    sender: mpsc::Sender<Event>,
    receiver: mpsc::Receiver<Event>,
    #[allow(dead_code)]
    handler: thread::JoinHandle<()>,
}

impl EventHandler {
    pub fn new(tick_rate: u64) -> Self {
        let tick_rate = Duration::from_millis(tick_rate);
        let fade_tick_rate = Duration::from_millis(FADE_DURATION_MILLIS / u64::from(FADE_STEPS));
        let (sender, receiver) = mpsc::channel();
        let handler = {
            let sender = sender.clone();

            //ratatuiチュートリアルからそのままパクってきた。
            //キー入力スレッド
            thread::spawn(move || {
                let mut last_tick = Instant::now();
                let mut last_fade_tick = Instant::now();
                loop {
                    let tick_remaining = tick_rate.saturating_sub(last_tick.elapsed());
                    let fade_remaining = fade_tick_rate.saturating_sub(last_fade_tick.elapsed());
                    let timeout = tick_remaining.min(fade_remaining);

                    if event::poll(timeout).expect("unable to poll for event") {
                        //ここでキーの読み取り。
                        let sent = match event::read().expect("unable to read event") {
                            CrosstermEvent::Key(e) => {
                                if e.kind == event::KeyEventKind::Press {
                                    sender.send(Event::Key(e))
                                } else {
                                    Ok(()) // ignore KeyEventKind::Release on windows
                                }
                            }
                            CrosstermEvent::Mouse(e) => sender.send(Event::Mouse(e)),
                            CrosstermEvent::Resize(w, h) => sender.send(Event::Resize(w, h)),
                            CrosstermEvent::FocusGained | CrosstermEvent::FocusLost => Ok(()), // ignore focus change events
                            _e => Ok(()),
                        };

                        if sent.is_err() {
                            break;
                        }
                    }

                    if last_tick.elapsed() >= tick_rate {
                        if sender.send(Event::Tick).is_err() {
                            break;
                        }
                        last_tick = Instant::now();
                    }

                    if last_fade_tick.elapsed() >= fade_tick_rate
                        && sender.send(Event::FadeTick).is_err()
                    {
                        break;
                    }
                    if last_fade_tick.elapsed() >= fade_tick_rate {
                        last_fade_tick = Instant::now();
                    }
                }
            })
        };

        Self {
            sender,
            receiver,
            handler,
        }
    }

    pub fn next(&self) -> Result<Event> {
        Ok(self.receiver.recv()?)
    }
}
