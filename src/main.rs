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

    // Контекстное меню (если открыто)
    if let Some((ref id, _pos)) = state.context_menu {
        let menu = context_menu_view(state, id);
        stack = stack.push(menu);
    }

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

fn context_menu_view<'a>(state: &'a Launcher, id: &'a str) -> Element<'a, Message> {
    let menu_content = iced::widget::Column::new()
        .spacing(2)
        .push(
            iced::widget::button(iced::widget::text("Сменить иконку").size(14))
                .on_press(Message::ContextMenuChangeIcon(id.to_string()))
                .width(Length::Fill)
        )
        .push(
            iced::widget::button(iced::widget::text("Удалить иконку").size(14))
                .on_press(Message::ContextMenuDelete(id.to_string()))
                .width(Length::Fill)
        );

    let menu_box = container(menu_content)
        .width(200)
        .padding(8)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.13, 0.09, 0.13, 0.96))),
            border: Border {
                color: Color::from_rgba(0.45, 0.89, 0.91, 0.5),
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        });

    // Внешний opaque + mouse_area — клик по фону закрывает меню
    let backdrop = opaque(
        mouse_area(
            container(space::horizontal())
                .width(Length::Fill)
                .height(Length::Fill)
                .style(|_theme| container::Style {
                    background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.01))),
                    ..Default::default()
                })
        )
        .on_press(Message::CloseContextMenu)
    );

    // Меню по центру экрана (позже — по позиции курсора)
    let centered = container(menu_box)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill);

    iced::widget::stack![backdrop, centered].into()
}
