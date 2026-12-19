mod canvas;
mod config;
mod desktop;
mod panel;
mod plus;
mod state;

use iced::widget::{container, mouse_area, opaque, space, text};
use iced::{Background, Border, Color, Element, Length};
use iced_layershell::application;
use iced_layershell::reexport::Anchor;
use iced_layershell::settings::{LayerShellSettings, Settings, StartMode};

use state::{Launcher, Message};

fn main() -> Result<(), iced_layershell::Error> {
    application(
        Launcher::new,
        "hypr-canvas-launcher",
        state::update,
        view,
    )
    .style(|_state, _theme| iced::theme::Style {
        background_color: Color::TRANSPARENT,
        text_color: Color::WHITE,
    })
    .settings(Settings {
        layer_settings: LayerShellSettings {
            size: Some((0, 0)),
            exclusive_zone: -1,
            anchor: Anchor::Left | Anchor::Right | Anchor::Top | Anchor::Bottom,
            start_mode: StartMode::Active,
            ..Default::default()
        },
        ..Default::default()
    })
    .subscription(state::subscription)
    .run()
}

fn view(state: &Launcher) -> Element<Message> {
    let canvas = canvas::view(state);
    let plus = plus::view(state, &state.plus_y);

    // Фон слоя — container с text(" ") и Fill (имеет размер!)
    let background = container(text(" ").size(1))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.13, 0.09, 0.13, 0.85))),
            ..Default::default()
        });

    // Холст — container с Fill
    let canvas_full = container(canvas)
        .width(Length::Fill)
        .height(Length::Fill);

    // Кнопка + — внизу по центру (align_y End + center_x Fill)
    let plus_bottom = container(plus)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(iced::Alignment::End)
        .center_x(Length::Fill);

    // Stack с ЯВНЫМ width/height Fill — ДО push
    let mut stack = iced::widget::Stack::new()
        .width(Length::Fill)
        .height(Length::Fill)
        .push(background)
        .push(canvas_full)
        .push(plus_bottom);

    if state.panel_open {
        let panel = panel::view(state);
        let background_click = opaque(
            mouse_area(
                container(opaque(panel))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_x(Length::Fill)
                    .center_y(Length::Fill)
                    .style(|_theme| container::Style {
                        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.02))),
                        ..Default::default()
                    })
            )
            .on_press(Message::PanelBackgroundClick)
        );
        stack = stack.push(background_click);
    }

    let content: Element<Message> = stack.into();

    state.motion.host(content).into()
}
