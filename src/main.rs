#![windows_subsystem = "windows"]

use iced::font;
use iced::widget::{center_x, column, container, row, text};
use iced::{Center, Element, Fill, Font, Task, Theme};
use iced_grid::{Column, State as GridState, grid};

pub fn main() -> iced::Result {
    let icon = iced::window::icon::from_file_data(include_bytes!("../app.png"), None).ok();
    iced::application(App::new, App::update, App::view)
        .window(iced::window::Settings {
            icon,
            ..Default::default()
        })
        .theme(Theme::CatppuccinMocha)
        .run()
}

struct App {
    columns: Vec<Column>,
    rows: Vec<Vec<String>>,
    grid: GridState,
    file_name: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    OpenFile,
    FileLoaded(Option<(String, Vec<String>, Vec<Vec<String>>)>),
}

fn pick_and_load_csv() -> Option<(String, Vec<String>, Vec<Vec<String>>)> {
    let path = rfd::FileDialog::new()
        .add_filter("CSV", &["csv", "tsv"])
        .pick_file()?;

    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();

    let file = std::fs::File::open(&path).ok()?;
    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(true)
        .from_reader(file);

    let headers: Vec<String> = rdr
        .headers()
        .map(|h| h.iter().map(|s| s.to_string()).collect())
        .unwrap_or_default();

    let rows: Vec<Vec<String>> = rdr
        .records()
        .filter_map(|r| r.ok())
        .map(|r| r.iter().map(|s| s.to_string()).collect())
        .collect();

    Some((file_name, headers, rows))
}

impl App {
    fn new() -> (Self, Task<Message>) {
        (
            Self {
                columns: Vec::new(),
                rows: Vec::new(),
                grid: GridState::new(),
                file_name: None,
            },
            Task::none(),
        )
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenFile => {
                // 用 std::future::ready 包装同步结果
                Task::perform(load_csv_task(), Message::FileLoaded)
            }
            Message::FileLoaded(Some((name, headers, rows))) => {
                self.file_name = Some(name);
                self.columns = headers.into_iter().map(Column::new).collect();
                self.rows = rows;
                self.grid = GridState::new();
                Task::none()
            }
            Message::FileLoaded(None) => Task::none(),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let toolbar = container(
            row![
                iced::widget::button("Open CSV").on_press(Message::OpenFile),
                text(self.file_name.as_deref().unwrap_or("No file loaded")),
            ]
            .spacing(20)
            .align_y(Center),
        )
        .padding(10)
        .width(Fill);

        let statusbar = container(
            text(format!(
                "Rows: {} | Columns: {}",
                self.rows.len(),
                self.columns.len()
            ))
            .size(12),
        )
        .padding(8)
        .width(Fill)
        .style(container::dark);

        let content: Element<'_, Message> = if self.columns.is_empty() {
            center_x(
                column![
                    text("No CSV loaded").size(24),
                    text("Click \"Open CSV\" to get started"),
                ]
                .spacing(10)
                .align_x(Center),
            )
            .center_y(Fill)
            .into()
        } else {
            grid(&self.grid, &self.columns, &self.rows)
                .font(Font::MONOSPACE)
                .header_font(Font {
                    weight: font::Weight::Bold,
                    ..Font::MONOSPACE
                })
                .width(Fill)
                .height(Fill)
                .into()
        };

        column![toolbar, content, statusbar].into()
    }
}

async fn load_csv_task() -> Option<(String, Vec<String>, Vec<Vec<String>>)> {
    pick_and_load_csv()
}
