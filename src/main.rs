//! Softfern Notes executable entry point.

use tracing::Level;

struct SoftfernProgram;

impl iced::Program for SoftfernProgram {
    type State = softfern_notes::app::AppState;
    type Message = softfern_notes::app::Message;
    type Theme = iced::Theme;
    type Renderer = iced::Renderer;
    type Executor = iced::executor::Default;

    fn name() -> &'static str {
        "softfern-notes"
    }

    fn settings(&self) -> iced::Settings {
        iced::Settings {
            default_font: softfern_notes::themes::font(
                &softfern_notes::config::Config::load()
                    .appearance
                    .font_family,
            ),
            ..iced::Settings::default()
        }
    }

    fn window(&self) -> Option<iced::window::Settings> {
        Some(main_window_settings())
    }

    fn boot(&self) -> (Self::State, iced::Task<Self::Message>) {
        softfern_notes::app::boot()
    }

    fn update(
        &self,
        state: &mut Self::State,
        message: Self::Message,
    ) -> iced::Task<Self::Message> {
        softfern_notes::app::update(state, message)
    }

    fn view<'a>(
        &self,
        state: &'a Self::State,
        window: iced::window::Id,
    ) -> iced::Element<'a, Self::Message, Self::Theme, Self::Renderer> {
        softfern_notes::app::view(state, window)
    }

    fn title(&self, state: &Self::State, window: iced::window::Id) -> String {
        softfern_notes::app::title(state, window)
    }

    fn theme(
        &self,
        state: &Self::State,
        _window: iced::window::Id,
    ) -> Option<Self::Theme> {
        Some(state.iced_theme())
    }

    fn scale_factor(&self, state: &Self::State, _window: iced::window::Id) -> f32 {
        state.config.appearance.ui_scale
    }

    fn subscription(&self, state: &Self::State) -> iced::Subscription<Self::Message> {
        softfern_notes::app::subscription(state)
    }
}

fn main() -> Result<(), iced_winit::Error> {
    let log_dir = softfern_notes::log_path()
        .inspect(|path| {
            let _ = std::fs::create_dir_all(
                path.parent().unwrap_or(std::path::Path::new(".")),
            );
        })
        .unwrap_or_else(|_| std::path::PathBuf::from("softfern-notes.log"));
    let parent = log_dir.parent().unwrap_or(std::path::Path::new("."));
    let file_name = log_dir
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("softfern-notes.log");
    let appender = tracing_appender::rolling::never(parent, file_name);
    let (writer, _guard) = tracing_appender::non_blocking(appender);
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .with_writer(writer)
        .with_ansi(false)
        .init();

    tracing::info!(
        "Starting {} {}",
        softfern_notes::APP_NAME,
        softfern_notes::APP_VERSION
    );

    iced_winit::run(SoftfernProgram)
}

fn main_window_settings() -> iced::window::Settings {
    let rgba = softfern_notes::platform::app_icon(64);
    iced::window::Settings {
        size: iced::Size::new(1160.0, 760.0),
        min_size: Some(iced::Size::new(820.0, 520.0)),
        position: iced::window::Position::Centered,
        exit_on_close_request: false,
        icon: iced::window::icon::from_rgba(rgba, 64, 64).ok(),
        ..iced::window::Settings::default()
    }
}
