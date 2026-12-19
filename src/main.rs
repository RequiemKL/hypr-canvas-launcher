mod canvas;
mod config;
mod desktop;
mod panel;
mod plus;
mod state;

use iced::widget::{container, mouse_area, opaque, space, text, Column};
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
    let plus = plus::view(state, &state.motion);

    let col = Column::new()
        .spacing(0)
        .push(canvas)
        .push(space::vertical())
        .push(plus)
        .push(space::vertical().height(20));

    let root = container(col)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.13, 0.09, 0.13, 0.85))),
            ..Default::default()
        });

    // Слой перетаскиваемой иконки (поверх всего)
    let dragging_layer: Element<Message> = if let Some(ref id) = state.dragging {
        // Клонируем имя, чтобы не держать заимствование cfg в возвращаемом Element
        let app_name: Option<String> = {
            let cfg = state.config.borrow();
            cfg.canvas.iter().find(|c| c.id == *id).map(|c| c.name.clone())
        };
        if let Some(name) = app_name {
            let x = state.drag_pos.x - state.drag_offset.x;
            let y = state.drag_pos.y - state.drag_offset.y;
            let ghost = container(
                text(name).size(14).color(Color::WHITE)
            )
            .padding(8)
            .style(|_theme| container::Style {
                background: Some(Background::Color(Color::from_rgba(0.13, 0.09, 0.13, 0.9))),
                border: Border {
                    color: Color::from_rgba(0.45, 0.89, 0.91, 0.6),
                    width: 2.0,
                    radius: 12.0.into(),
                },
                ..Default::default()
            });
            iced::widget::pin(ghost).x(x).y(y).into()
        } else {
            container(space::horizontal()).into()
        }
    } else {
        container(space::horizontal()).into()
    };

    let content: Element<Message> = if state.panel_open {
        let panel = panel::view(state);

        // Канон iced: opaque( mouse_area( center( opaque( panel ) ) ) )
        // Внешний opaque — ловит клики, mouse_area — цель клика по фону,
        // внутренний opaque — стоп клики по панели
        let background = opaque(
            mouse_area(
                container(
                    opaque(panel)
                )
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

        iced::widget::stack![root, background, dragging_layer].into()
    } else {
        iced::widget::stack![root, dragging_layer].into()
    };

    state.motion.host(content).into()
}
