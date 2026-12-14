use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    macros::text,
    style::{Color, Style},
    widgets::{Block, Gauge, List, Paragraph},
};

use crate::{app::App, browser::Browser};

pub struct UI {
    header_area: Rect,
    #[allow(dead_code)]
    body_area: Rect,
    explorer_area: Rect,
    info_area: Rect,
    no_file_message: Rect,
    #[allow(dead_code)]
    inner_info: Rect,
    title_area: Rect,
    #[allow(dead_code)]
    jacket_area: Rect,
    bar_area: Rect,
    #[allow(dead_code)]
    file_info_area: Rect,
    footer_area: Rect,
    theme: Style,
}

impl UI {
    pub fn new(frame: &Frame) -> Self {
        //area setting
        let block = Block::new();

        let [header_area, body_area, footer_area] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
            Constraint::Length(5),
        ])
        .areas(frame.area());

        let [explorer_area, info_area] =
            Layout::horizontal([Constraint::Fill(3), Constraint::Fill(4)]).areas(body_area);

        let no_file_message = block
            .inner(explorer_area)
            .centered_vertically(Constraint::Length(1));

        let inner_info = block.inner(info_area);

        let [title_area, jacket_area, bar_area, file_info_area] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(3),
            Constraint::Length(2),
            Constraint::Length(3),
        ])
        .margin(3)
        .areas(inner_info);

        //color theme
        //app.rsのほうが適してるかも
        let theme = Style::default().fg(Color::Gray);

        Self {
            header_area,
            body_area,
            explorer_area,
            info_area,
            no_file_message,
            inner_info,
            title_area,
            jacket_area,
            bar_area,
            file_info_area,
            footer_area,
            theme,
        }
    }

    //ここ整理したい。
    //レンダリングする内容をstructでまとめる?
    pub fn render(self, browser: &mut Browser, app: &mut App, frame: &mut Frame) {
        //ここ修正する。
        let selected = browser.list_state.selected();

        let filename = selected
            .and_then(|i| browser.files.get(i))
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();

        let dir_name = browser
            .current_dir
            .file_name()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or("!unknown filename!".to_string());

        let filenames = browser.display.clone();

        //content

        let explorer = List::new(filenames)
            .block(Block::bordered().title(browser.current_dir.display().to_string()))
            .style(self.theme)
            .highlight_style(Style::new().reversed())
            .highlight_symbol("> ")
            .scroll_padding(4);

        if app.player.empty() {
            let infos = Paragraph::new(filename.clone())
                .centered()
                .block(Block::bordered().title(dir_name).border_style(self.theme));
            frame.render_widget(infos, self.info_area);
        } else {
            let infos = Paragraph::new("").centered().block(
                Block::bordered()
                    .title(app.playing_album.clone().unwrap_or_default())
                    .border_style(self.theme)
                    .border_type(ratatui::widgets::BorderType::Thick),
            );

            let index = app.queue.len() - app.player.len();
            let name = app.queue[index].clone();

            let title = Paragraph::new(text!["\n", name]).centered();

            let ratio = match app.play_duration[index] {
                Some(d) if d != 0.0 => (app.player.get_pos().as_secs_f64() / d).clamp(0.0, 1.0),
                _ => 0.0,
            };
            let bar = Gauge::default()
                .block(Block::new().title("Playing"))
                .gauge_style(Style::new().white().on_black())
                .label("")
                .ratio(ratio);

            self.render_header(app, frame);

            frame.render_widget(infos, self.info_area);
            frame.render_widget(title, self.title_area);
            frame.render_widget(bar, self.bar_area);
        }

        let footer =
            Paragraph::new("".to_string()).block(Block::bordered().border_style(self.theme));

        //rendering

        frame.render_stateful_widget(explorer, self.explorer_area, &mut browser.list_state);

        if browser.display.is_empty() {
            frame.render_widget(Paragraph::new("no files!").centered(), self.no_file_message);
        }

        frame.render_widget(footer, self.footer_area);
    }

    fn render_header(&self, app: &App, frame: &mut Frame) {
        let header = Paragraph::new(app.now_playing())
            .block(Block::bordered().title("GrayDisc").border_style(self.theme));

        frame.render_widget(header, self.header_area);
    }
}
