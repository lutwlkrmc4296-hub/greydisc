use color_eyre::eyre::Result;
//内部の状態とかを保持しておく構造体

use ratatui::style::{Color, Style};
use rodio::{Float, MixerDeviceSink, Player, Source};
use std::{fs::File, path::PathBuf, vec};

use crate::browser::Browser;

pub struct App {
    //appの変数をアプリ内で変更出来たら面白そう。
    //マイクラのコマンド的な。

    //manage loop continue
    pub quit: bool,

    //いま再生してるファイルの情報
    pub playing_album: Option<String>,
    pub queue: Vec<String>,
    pub playing_filename: Option<String>,
    pub play_duration: Vec<Option<f64>>,

    volume: Float,

    //rodio
    #[allow(dead_code)]
    handle: MixerDeviceSink,

    pub player: Player,

    pub theme: Style,
}

impl App {
    pub fn new() -> Result<Self> {
        let handle = rodio::DeviceSinkBuilder::open_default_sink()?;
        let player = rodio::Player::connect_new(handle.mixer());
        let theme = Style::default().fg(Color::Gray);

        Ok(Self {
            quit: false,
            playing_album: None,
            playing_filename: None,
            queue: vec![],
            play_duration: vec![],
            volume: 1.0,
            handle,
            player,
            theme,
        })
    }

    pub fn tick(&self) {}

    //when q is pressed
    pub fn quit(&mut self) {
        self.player.clear();
        self.quit = true;
    }

    //when space is pressed
    pub fn pause(&self) {
        if self.player.is_paused() {
            self.player.play();
        } else {
            self.player.pause();
        }
    }

    //when b is pressed
    pub fn abandon(&mut self) {
        self.queue = vec![];
        self.play_duration = vec![];
        self.player.clear();
    }

    //when n is pressed
    pub fn lower_volume(&mut self) {
        self.volume = (self.volume - 0.05).clamp(0.0, 1.0);

        self.player.set_volume(self.volume);
    }

    //when p is pressed
    pub fn incre_volume(&mut self) {
        self.volume = (self.volume + 0.05).clamp(0.0, 1.0);

        self.player.set_volume(self.volume);
    }

    //get the name of playing file
    pub fn now_playing(&self) -> String {
        if self.player.len() == 0 {
            return "Pick your music for today!".to_string();
        }

        self.queue[self.queue.len() - self.player.len()].clone()
    }

    pub fn play(&mut self, files: &[PathBuf], index: usize) {
        //情報を流し込むようなデザインにしたい。案はない。
        //パイプから名前を入れて表示する的な。

        //playされたら前にplayしてたやつを捨てる。
        //読み込んだファイルがエラーだと曲が消えたまま
        //エラーだったら今再生してる曲を再生したままにしたい。
        self.abandon();

        //indexは選んだファイルの位置
        for path in &files[index..] {
            let file = match File::open(path) {
                Ok(path) => path,
                Err(_) => {
                    continue;
                }
            };

            //let filebuf = BufReader::new(file); BufReaderで包んだやつをtry_fromに渡すと動かない。

            let source = match rodio::Decoder::try_from(file) {
                Ok(source) => source,
                Err(e) => {
                    if path.is_dir() {
                        continue;
                    }
                    println!("decode failed: {:?}: {e} / {e:?}", path);
                    continue;
                }
            };

            self.queue.push(Browser::path_to_name(path));

            self.play_duration
                .push(source.total_duration().map(|d| d.as_secs_f64()));
            self.player.append(source);
        }

        self.player.play();
    }
}
