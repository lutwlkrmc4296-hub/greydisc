use std::time::Duration;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    symbols,
    widgets::{Block, BorderType, Gauge, LineGauge, List, Paragraph},
};
use ratatui_image::{Resize, StatefulImage, picker::ProtocolType};

use crate::{
    app::App,
    browser::{
        Browser,
        SortType::{NatordAz, NatordZa, Std},
    },
};

pub struct Ui {
    header_area: Rect,
    #[allow(dead_code)]
    body_area: Rect,
    explorer_area: Rect,
    sort_type_area: Rect,
    volume_area: Rect,
    volume_display_area: Rect,
    player_area: Rect,
    no_file_message: Rect,
    title_area: Rect,
    #[allow(dead_code)]
    jacket_area: Rect,
    bar_area: Rect,
    file_info_area: Rect,
    command_area: Rect,
}

impl Ui {
    pub fn new(frame: &Frame) -> Self {
        //area setting
        let block = Block::new();

        let [header_area, blank_area, body_area, command_area] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(6),
        ])
        .areas(frame.area());

        let [explorer_area, player_area] =
            Layout::horizontal([Constraint::Fill(3), Constraint::Fill(4)]).areas(body_area);

        let no_file_message = block
            .inner(explorer_area)
            .centered_vertically(Constraint::Length(1));

        let [title_area, jacket_area, bar_area, file_info_area] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(2),
            Constraint::Length(3),
        ])
        .margin(3)
        .areas(player_area);

        let [sort_type_area, volume_display_area, volume_area] = Layout::horizontal([
            Constraint::Fill(3),
            Constraint::Fill(2),
            Constraint::Fill(2),
        ])
        .horizontal_margin(4)
        .areas(blank_area);

        Self {
            header_area,
            body_area,
            explorer_area,
            sort_type_area,
            volume_area,
            volume_display_area,
            player_area,
            no_file_message,
            title_area,
            jacket_area,
            bar_area,
            file_info_area,
            command_area,
        }
    }

    //ここ整理したい。
    pub fn render(self, browser: &mut Browser, app: &mut App, frame: &mut Frame) {
        //背景色が時間経過で微妙に変わるとかどうすか
        let bg = Block::new().bg(Color::Rgb(27, 29, 33));
        frame.render_widget(bg, frame.area());

        self.render_header(app, frame);

        self.render_blank(app, browser, frame);

        self.render_explorer(browser, app, frame);

        self.render_player(browser, app, frame);

        self.render_command(app, frame);

        // WezTerm(Windows)対策:カーソルが非表示だと画像の位置がずれるため、右下に表示しておく
        if app.picker.protocol_type() == ProtocolType::Iterm2 {
            let area = frame.area();
            frame.set_cursor_position((
                area.right().saturating_sub(1),
                area.bottom().saturating_sub(1),
            ));
        }
    }

    fn render_header(&self, app: &App, frame: &mut Frame) {
        let header = Paragraph::new(app.now_playing()).style(app.theme).block(
            Block::bordered()
                .title("GreyDisc")
                .border_style(app.theme)
                .border_type(BorderType::Rounded)
                .title_style(app.theme),
        );

        frame.render_widget(header, self.header_area);
    }

    fn render_blank(&self, app: &mut App, browser: &mut Browser, frame: &mut Frame) {
        if app.sort_life_time > 0 {
            let sort = match browser.sort_type {
                NatordAz => Paragraph::new("SortType: Natord (A-Z)").right_aligned(),
                NatordZa => Paragraph::new("SortType: Natord (Z-A)").right_aligned(),
                Std => Paragraph::new("SortType:Std").right_aligned(),
            };

            frame.render_widget(sort, self.sort_type_area);
            app.sort_life_time -= 1;
        }

        if app.volume_life_time > 0 {
            let volume = LineGauge::default()
                .ratio(app.volume.into())
                .unfilled_symbol(symbols::DOT)
                .filled_symbol(symbols::block::HALF)
                .label("");

            frame.render_widget(volume, self.volume_area);
            app.volume_life_time -= 1;
        } else {
            let keymap = Paragraph::new("n▼ p▲");

            frame.render_widget(keymap, self.volume_area);
        }

        let volume_display = Paragraph::new("volume: ").right_aligned();
        frame.render_widget(volume_display, self.volume_display_area);
    }

    fn render_explorer(&self, browser: &mut Browser, app: &App, frame: &mut Frame) {
        let explorer = List::new(browser.display.clone())
            .block(
                Block::bordered()
                    .title(browser.current_dir.to_string_lossy().into_owned())
                    .border_type(BorderType::Rounded),
            )
            .style(app.theme)
            .highlight_style(Style::new().reversed())
            .highlight_symbol("> ")
            .scroll_padding(4);

        if browser.display.is_empty() {
            frame.render_widget(Paragraph::new("no files!").centered(), self.no_file_message);
        }

        frame.render_stateful_widget(explorer, self.explorer_area, &mut browser.list_state);
    }

    fn render_player(&self, browser: &mut Browser, app: &mut App, frame: &mut Frame) {
        match app.playing_index {
            Some(i) => {
                let infos = if app.is_audio_mode() {
                    Paragraph::new("").centered().block(
                        Block::bordered()
                            .border_type(BorderType::Double)
                            .title(
                                app.playing_album
                                    .clone()
                                    .unwrap_or("Unknown Album".to_string()),
                            )
                            .border_style(app.theme),
                    )
                } else {
                    Paragraph::new("").centered().block(
                        Block::bordered()
                            .title(
                                app.playing_album
                                    .clone()
                                    .unwrap_or("Unknown Album".to_string()),
                            )
                            .border_style(app.theme),
                    )
                };

                let ratio = match app.play_duration {
                    Some(d) if d.as_secs_f64() != 0.0 => {
                        (app.player.get_pos().as_secs_f64() / d.as_secs_f64()).clamp(0.0, 1.0)
                    }
                    _ => 0.0,
                };

                let bar = Gauge::default()
                    .block(Block::new().title("Playing"))
                    .gauge_style(Style::new().white().on_black())
                    .label("")
                    .ratio(ratio);

                let position = Some(app.player.get_pos());

                let file_info = Paragraph::new(format!(
                    "{:} / {}",
                    Ui::fmt(&position),
                    Ui::fmt(&app.play_duration)
                ));

                let blocks = Block::bordered();
                frame.render_widget(blocks, self.jacket_area);
                let image = StatefulImage::default().resize(Resize::Scale(None));
                frame.render_stateful_widget(image, self.jacket_area, &mut app.jacket);

                frame.render_widget(infos, self.player_area);
                frame.render_widget(app.queue[i].clone(), self.title_area);
                frame.render_widget(bar, self.bar_area);
                frame.render_widget(file_info, self.file_info_area);
            }
            None => {
                let infos = Paragraph::new(browser.hover_filename.clone())
                    .style(app.theme)
                    .centered()
                    .block(
                        Block::bordered()
                            .title(browser.current_dir_name.clone())
                            .border_style(app.theme)
                            .border_type(BorderType::Rounded)
                            .title_style(app.theme),
                    );
                frame.render_widget(infos, self.player_area);
            }
        }
    }

    fn render_command(&self, app: &App, frame: &mut Frame) {
        let message = List::new(app.message.clone()).style(app.theme).block(
            Block::bordered()
                .title("Message".to_string())
                .title_style(app.theme)
                .border_style(app.theme)
                .border_type(BorderType::Double),
        );

        //rendering

        frame.render_widget(message, self.command_area);
    }

    fn fmt(duration: &Option<Duration>) -> String {
        //曲の長さを--:--表記にしてくれるやつ

        match duration {
            Some(d) => {
                let minute = d.as_secs() / 60;
                let second = d.as_secs() % 60;
                format!("{:}:{:02}", minute, second)
            }
            None => "--:--".to_string(),
        }
    }
}
