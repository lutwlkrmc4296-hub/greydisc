use color_eyre::eyre::Result;
use ratatui_image::{
    picker::{Picker, ProtocolType},
    protocol::StatefulProtocol,
};
//内部の状態とかを保持しておく構造体

use core::panic;
use ratatui::style::{Color, Style};
use rodio::{MixerDeviceSink, Player, Source};
use std::{fs::File, path::PathBuf, time::Duration, vec};

use crate::browser::Browser;

pub struct App {
    //appの変数をアプリ内で変更出来たら面白そう。
    //マイクラのコマンド的な。

    //manage loop continue
    pub quit: bool,

    //いま再生してるファイルの情報
    pub queue: Vec<String>,
    pub playing_files: Vec<PathBuf>,
    pub playing_album: Option<String>,
    pub playing_index: Option<usize>,
    pub play_duration: Option<Duration>,
    pub jacket: StatefulProtocol,
    pub picker: Picker,

    pub volume: f32,

    //rodio
    #[allow(dead_code)]
    handle: MixerDeviceSink,

    pub player: Player,

    pub theme: Style,

    pub message: Vec<String>,

    //volumeとかを表示する時間を管理する。0より多かったら現在のvolumeを表示
    pub volume_life_time: usize,
    pub sort_life_time: usize,

    pub skip_time: Duration,

    fade_state: Option<FadeState>,
}

pub const FADE_STEPS: u8 = 25;
pub const FADE_DURATION_MILLIS: u64 = 1000;

enum FadeState {
    In { remaining: u8, from: f32, to: f32 },
    Out { remaining: u8, from: f32 },
}

impl App {
    pub fn new() -> Result<Self> {
        let mut handle = rodio::DeviceSinkBuilder::open_default_sink()?;
        handle.log_on_drop(false);
        let player = rodio::Player::connect_new(handle.mixer());
        let theme = Style::default().fg(Color::Rgb(232, 236, 255));
        let message = vec!["app started successfully".to_string()];
        let mut picker = Picker::from_query_stdio()?;

        //ここでweztermの設定を変えないと画像がうまく表示されないらしい。
        let is_wezterm = std::env::var("TERM_PROGRAM").is_ok_and(|v| v == "WezTerm");
        if is_wezterm && picker.protocol_type() == ProtocolType::Halfblocks {
            picker.set_protocol_type(ProtocolType::Iterm2);
        }
        //よくわからんけどweztermだとカーソル消されへんらしい

        let jacket = App::no_album(&picker);

        Ok(Self {
            quit: false,
            queue: vec![],
            playing_files: vec![],
            playing_album: None,
            playing_index: None,
            play_duration: None,
            jacket,
            picker,
            volume: 1.0,
            handle,
            player,
            theme,
            message,
            volume_life_time: 0,
            sort_life_time: 0,
            skip_time: Duration::from_secs(5),
            fade_state: None,
        })
    }

    pub fn tick(&mut self) {
        self.volume_life_time = self.volume_life_time.saturating_sub(1);
        self.sort_life_time = self.sort_life_time.saturating_sub(1);
    }

    pub fn fade_tick(&mut self) {
        let Some(fade) = self.fade_state.take() else {
            return;
        };

        match fade {
            FadeState::In {
                remaining,
                from,
                to,
            } => {
                let progress = ((FADE_STEPS - remaining + 1) as f32) / FADE_STEPS as f32;
                let eased_progress = progress * progress;
                self.player.set_volume(from + (to - from) * eased_progress);

                if remaining > 1 {
                    self.fade_state = Some(FadeState::In {
                        remaining: remaining - 1,
                        from,
                        to,
                    });
                } else {
                    self.player.set_volume(to);
                }
            }
            FadeState::Out { remaining, from } => {
                let progress = ((FADE_STEPS - remaining + 1) as f32) / FADE_STEPS as f32;
                let remaining_progress = 1.0 - progress;
                let eased_remaining = remaining_progress * remaining_progress * remaining_progress;
                self.player.set_volume(from * eased_remaining);

                if remaining > 1 {
                    self.fade_state = Some(FadeState::Out {
                        remaining: remaining - 1,
                        from,
                    });
                } else {
                    self.player.set_volume(0.0);
                    self.player.pause();
                    self.player.set_volume(self.volume);
                }
            }
        }
    }

    //when q is pressed
    pub fn quit(&mut self) {
        self.player.clear();
        self.quit = true;
    }

    pub fn play_one(&mut self, browser: &Browser) {
        if let Some(index) = browser.list_state.selected() {
            let path = &browser.files[index];

            self.playing_files.push(path.to_path_buf());
            self.queue.push(Browser::path_to_name(path));
            self.playing_index = Some(0);

            let filename = path
                .file_stem()
                .map(|f| f.to_string_lossy().into_owned())
                .unwrap_or("unable to get filename".to_string());
            self.display_message(&format!("Start Mono playing: {}", filename));

            self.play();
        }
    }

    //when space is pressed while playing
    pub fn pause(&mut self) {
        if self.player.is_paused() {
            self.display_message("restart player");
            self.player.set_volume(0.0);
            self.player.play();
            self.fade_state = Some(FadeState::In {
                remaining: FADE_STEPS,
                from: 0.0,
                to: self.volume,
            });
        } else {
            self.display_message("pause player");
            self.fade_state = Some(FadeState::Out {
                remaining: FADE_STEPS,
                from: self.player.volume(),
            });
        }
    }

    //when b is pressed
    pub fn abandon(&mut self) {
        self.queue = vec![];
        self.playing_files = vec![];
        self.playing_index = None;
        self.play_duration = None;
        self.player.set_volume(self.volume);
        self.player.clear();
        self.display_message("queue reset");
    }

    //when n is pressed
    pub fn lower_volume(&mut self) {
        self.volume_life_time = 15;

        self.volume = (self.volume - 0.05).clamp(0.0, 1.0);

        self.player.set_volume(self.volume);
    }

    //when p is pressed
    pub fn incre_volume(&mut self) {
        self.volume_life_time = 15;

        self.volume = (self.volume + 0.05).clamp(0.0, 1.0);

        self.player.set_volume(self.volume);
    }

    //when sheft + j is pressed
    pub fn next_track(&mut self) {
        if let Some(i) = self.playing_index {
            if i < self.playing_files.len() - 1 {
                self.player.clear();
                self.playing_index = Some(i + 1);
                self.play();
            } else {
                self.display_message("Error: No next track");
            }
        }
    }

    //when sheft + k is pressed
    pub fn prev_track(&mut self) {
        if let Some(i) = self.playing_index {
            if i > 0 {
                self.player.clear();
                self.playing_index = Some(i - 1);
                self.play();
            } else {
                self.display_message("Error: No previous track");
            }
        }
    }

    //when sheft + l is pressed
    pub fn skip_sec(&mut self) {
        let result = self.player.get_pos() + self.skip_time;

        //cargo clippy --fix --allow-dirty連打してたらできた。
        if let Some(d) = self.play_duration
            && d > result
            && let Err(e) = self.player.try_seek(result)
        {
            self.display_message(&format!("Error: {e}"))
        }
    }

    //when sheft + h is pressed
    pub fn back_sec(&mut self) {
        if self.player.empty() {
            return;
        }

        if self.player.get_pos() > self.skip_time {
            let result = self.player.get_pos() - self.skip_time;

            if let Err(e) = self.player.try_seek(result) {
                self.display_message(&format!("Error: {e}"));
            }
        }
    }

    //get the name of playing file
    pub fn now_playing(&self) -> String {
        match self.playing_index {
            Some(i) => self.queue[i].to_string(),
            None => "Pick your music for today!".to_string(),
        }
    }

    //when l is pressed on file
    pub fn set_player(&mut self, files: &[PathBuf], index: usize) {
        //情報を流し込むようなデザインにしたい。案はない。
        //パイプから名前を入れて表示する的な。

        //playされたら前にplayしてたやつを捨てる。
        //読み込んだファイルがエラーだと曲が消えたまま
        //エラーだったら今再生してる曲を再生したままにしたい。
        self.abandon();

        //indexは選んだファイルの位置

        for path in &files[0..] {
            self.playing_files.push(path.to_path_buf());
            self.queue.push(Browser::path_to_name(path));
        }
        self.playing_index = Some(index);
        self.play();
    }

    pub fn play(&mut self) {
        if let Some(i) = self.playing_index {
            let path = &self.playing_files[i];

            let file = match File::open(path) {
                Ok(path) => path,
                Err(e) => {
                    //file open error
                    self.display_message(&format!("Error! : file open error. {e}"));
                    return;
                }
            };

            //let filebuf = BufReader::new(file);
            //BufReaderで包んだやつをtry_fromに渡すと動かない。

            let source = match rodio::Decoder::try_from(file) {
                Ok(source) => source,
                Err(e) => {
                    //decoding error
                    self.display_message(&format!("Error! : decoding error. {e}"));
                    return;
                }
            };

            self.play_duration = source.total_duration();

            if let Some(i) = self.playing_index {
                self.display_message(&format!("Start playing:{}", self.queue[i]));
            };
            self.player.append(source);
            self.player.play();
        }
    }

    pub fn display_message(&mut self, message: &str) {
        const MESSAGE_LIMIT: usize = 4;

        if self.message.len() >= MESSAGE_LIMIT {
            //4行を超えたら古いメッセージから消えてほしい
            self.message.remove(0);
        }

        self.message.push(message.to_string());
    }

    pub fn no_album(picker: &Picker) -> StatefulProtocol {
        const DEFAULT_JACKET: &[u8] = include_bytes!("../images/default.png");
        if let Ok(img) = image::load_from_memory(DEFAULT_JACKET) {
            picker.new_resize_protocol(img)
        } else {
            panic!("Not found defalut.png. Please rebuild this project.")
        }
    }
}
