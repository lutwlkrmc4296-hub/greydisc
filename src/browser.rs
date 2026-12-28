use dirs::{audio_dir, home_dir};
use natord::{self, compare};
use ratatui::widgets::ListState;
use std::path::{Path, PathBuf};

use crate::{
    app::App,
    browser::SortType::{NatordAz, NatordZa, Std},
};
pub struct Browser {
    pub current_dir: PathBuf,
    //カーソルを合わせてるファイル
    pub list_state: ListState,

    //current_dirのファイルパスをまとめとくやつ
    pub files: Vec<PathBuf>,

    //画面に表示するファイル名
    pub display: Vec<String>,

    pub hover_filename: String,
    pub current_dir_name: String,

    pub sort_type: SortType,
}
impl Browser {
    //Browserにdefaultを生やせだのとかのwarnが出るので抑える。
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let current_dir = audio_dir().unwrap_or_else(|| home_dir().unwrap());
        let mut files = Browser::get_pathes(&current_dir);

        files.sort();

        let display = Browser::make_display(&files);
        let mut list_state = ListState::default();
        list_state.select(if files.is_empty() { None } else { Some(0) });

        let current_dir_name = current_dir
            .file_name()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or("!unknown filename!".to_string());

        let hover_filename = match list_state.selected() {
            Some(i) => display[i].clone(),
            None => "Nothings here".to_string(),
        };

        Self {
            current_dir,
            list_state,
            files,
            display,
            current_dir_name,
            hover_filename,
            sort_type: NatordAz,
        }
    }

    //when h is pressed
    pub fn back_dir(&mut self) {
        let mut index = 0;

        if let Some(parent) = self.current_dir.parent() {
            let mut tmp_file = Browser::get_pathes(parent);
            tmp_file.sort();

            index = tmp_file
                .iter()
                .position(|p| *p == self.current_dir)
                .unwrap_or(0);

            self.current_dir = parent.to_path_buf();
        }

        self.move_dir(index);
    }

    //when l, enter is pressed
    pub fn selected(&mut self, app: &mut App) {
        if self.files.is_empty() {
            //ディレクトリ内のファイル数が0の時の処理
            return;
        }

        let Some(i) = self.list_state.selected() else {
            //選んでるファイルのindexを取得
            //ファイル数0は上ではじいてるのでここには来ないはず
            return;
        };

        //selected path
        let path = self.files[i].clone();

        //lはディレクトリ移動と再生の二つの役割を持てる。
        if self.files[i].is_dir() {
            //選んだのがディレクトリならcurrent_dirを変更したりする。
            self.enter_dir(&path);
        } else if self.files[i].is_file() {
            //選んだのがファイルなら再生。
            app.playing_album = self
                .current_dir
                .file_name()
                .map(|p| p.to_string_lossy().to_string());

            app.set_player(&self.files, i);
            Browser::get_jacket(&self.current_dir, app);
        }
    }

    //when j is pressed
    pub fn down_select(&mut self) {
        self.list_state.select_next();
        self.change_cursor();
    }

    //when k is pressed
    pub fn up_select(&mut self) {
        self.list_state.select_previous();
        self.change_cursor();
    }

    //set displaying file name
    pub fn make_display(files: &[PathBuf]) -> Vec<String> {
        files
            .iter()
            .map(|p| {
                let name = Browser::path_to_name(p);
                if p.is_dir() {
                    format!("/{}", name)
                } else {
                    name
                }
            })
            .collect()
    }

    //made by claude
    //convert path to String
    pub fn path_to_name(path: &Path) -> String {
        path.file_name() // Option<&OsStr>
            .map(|n| n.to_string_lossy().into_owned()) // Cow<str> -> String
            .unwrap_or_default() // None なら空文字
    }

    pub fn change_sort(&mut self, app: &mut App) {
        app.sort_life_time = 15;

        self.sort_type = match self.sort_type {
            NatordAz => NatordZa,
            NatordZa => Std,
            Std => NatordAz,
        };
        self.sort();
    }

    //-----------------private functions------------------------

    fn enter_dir(&mut self, path: &Path) {
        self.current_dir = path.to_path_buf();
        self.move_dir(0);
    }

    fn move_dir(&mut self, index: usize) {
        //ファイルのパスを得る、パスのソート、パスのファイルネーム変換
        self.files = Browser::get_pathes(&self.current_dir);
        self.sort();
        self.display = Browser::make_display(&self.files.clone());

        let selected = if self.files.is_empty() {
            None
        } else {
            Some(index.min(self.files.len() - 1))
        };

        self.list_state.select(selected);

        self.current_dir_name = self
            .current_dir
            .file_name()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or("!unknown filename!".to_string());

        self.change_cursor();
    }

    fn change_cursor(&mut self) {
        //いまカーソルを置いているファイルの名前を返す。
        self.hover_filename = self
            .list_state
            .selected()
            .and_then(|i| self.display.get(i).or_else(|| self.display.last()))
            .cloned()
            .unwrap_or_else(|| "Nothings here".to_string());
    }

    fn get_pathes(path: &Path) -> Vec<PathBuf> {
        let mut files: Vec<PathBuf> = vec![];

        //std::path::PathBufのdocsにあるread_dirのexampleそのまんま
        //↑if letでちょっとだけ包んだ

        //permissionの確認
        if let Ok(path) = path.read_dir() {
            //filesにpathをプッシュしまくる。permission errorの奴は通ってこれないはず。
            for entry in path.flatten() {
                let p = entry.path();
                if p.is_dir() || Browser::is_audio(&p) {
                    files.push(entry.path());
                }
            }
        }

        files
    }

    fn get_jacket(path: &Path, app: &mut App) {
        //ファイル捜査
        let mut image_path = None;
        if let Ok(path) = path.read_dir() {
            for entry in path.flatten() {
                let p = entry.path();
                if Browser::is_jacket(&p) {
                    image_path = Some(p);
                }
            }
        }

        //画像の中身をコンパイル時にすでに取得
        const DEFAULT_JACKET: &[u8] = include_bytes!("../images/default.png");

        let user_image = match image_path {
            Some(p) => match image::open(&p) {
                Ok(img) => Some(img),
                Err(e) => {
                    app.display_message(&format!("Cannot load jacket image: {e}"));
                    None
                }
            },
            None => None,
        };

        let image = user_image.unwrap_or_else(|| {
            image::load_from_memory(DEFAULT_JACKET)
                .expect("missing default jacket: ReBuild the project")
        });

        app.jacket = app.picker.new_resize_protocol(image);
    }

    fn is_audio(path: &Path) -> bool {
        //made by claude
        //拡張子がwav,m4aのどちらかであることを確認するメソッド
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("wav") || e.eq_ignore_ascii_case("m4a"))
            .unwrap_or(false)
    }

    fn is_jacket(path: &Path) -> bool {
        //与えられたパスが画像かどうかを返す。
        //ジャケットはpng、jpg対応
        //拡張子がpng,jpgでかつファイル名がjacketであるかを判別
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("png") || e.eq_ignore_ascii_case("jpg"))
            .unwrap_or(false)
            & path
                .file_stem()
                .and_then(|f| f.to_str())
                .map(|f| f.eq_ignore_ascii_case("jacket"))
                .unwrap_or(false)
    }

    fn sort(&mut self) {
        //ソートタイプを変更できる機能とかよさそう。

        match self.sort_type {
            SortType::NatordAz => self.files.sort_by(|a, b| {
                let a_name = a.file_name().unwrap_or_default().to_string_lossy();
                let b_name = b.file_name().unwrap_or_default().to_string_lossy();
                compare(&a_name, &b_name)
            }),
            SortType::NatordZa => self.files.sort_by(|a, b| {
                let a_name = a.file_name().unwrap_or_default().to_string_lossy();
                let b_name = b.file_name().unwrap_or_default().to_string_lossy();
                compare(&b_name, &a_name)
            }),
            SortType::Std => self.files.sort(),
        }

        self.display = Browser::make_display(&self.files.clone());
    }
}

#[derive(PartialEq)]
pub enum SortType {
    NatordAz,
    NatordZa,
    Std,
}
