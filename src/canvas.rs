use iced::widget::{container, mouse_area, image, pin, svg, text};
use iced::{Background, Border, Color, Element, Length};
use tux_icons::icon_fetcher::IconFetcher;

use crate::state::{Launcher, Message};

pub fn view<'a>(state: &'a Launcher) -> Element<'a, Message> {
    // Базовый слой — container с Fill и фоном
    let full_screen = container(text(" ").size(1))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.01))),
            ..Default::default()
        });

    // Stack с ЯВНЫМ width/height Fill — ДО push
    let mut stack = iced::widget::Stack::new()
        .width(Length::Fill)
        .height(Length::Fill)
        .push(full_screen);

    let cfg = state.config.borrow();
    let fetcher = IconFetcher::new();

    for entry in &cfg.canvas {
        let hovered = state.hovered_icon.as_deref() == Some(entry.id.as_str());
        let is_dragging = state.dragging.as_deref() == Some(entry.id.as_str());

        let icon_path = fetcher.get_icon_path(&entry.icon);
        let icon_element: Element<Message> = if let Some(path) = icon_path {
            let path_str = path.to_string_lossy().to_string();
            if path_str.ends_with(".svg") {
                svg(svg::Handle::from_path(&path_str)).width(96).height(96).into()
            } else {
                image(image::Handle::from_path(&path_str)).width(96).height(96).into()
            }
        } else {
            text("🔥").size(72).into()
        };

        let styled = container(icon_element)
            .width(144)
            .height(144)
            .center_x(144)
            .center_y(144)
            .style(move |_theme| container::Style {
                background: Some(Background::Color(if is_dragging {
                    Color::from_rgba(0.45, 0.89, 0.91, 0.35)
                } else if hovered {
                    Color::from_rgba(0.45, 0.89, 0.91, 0.18)
                } else {
                    Color::from_rgba(0.13, 0.09, 0.13, 0.75)
                })),
                border: Border {
                    color: if hovered || is_dragging {
                        Color::from_rgba(0.45, 0.89, 0.91, 0.5)
                    } else {
                        Color::from_rgba(0.96, 0.92, 0.95, 0.08)
                    },
                    width: 1.0,
                    radius: 16.0.into(),
                },
                ..Default::default()
            });

        let icon_area = mouse_area(styled)
            .on_enter(Message::IconEnter(entry.id.clone()))
            .on_exit(Message::IconExit(entry.id.clone()))
            .on_press(Message::IconPress(entry.id.clone()))
            .on_right_press(Message::IconRightClick(entry.id.clone(), iced::Point::ORIGIN));

        // Pin с Fill — limits.bounds() = размер Stack (1920x1080)
        let pinned = pin(icon_area)
            .x(entry.x as f32)
            .y(entry.y as f32)
            .width(Length::Fill)
            .height(Length::Fill);

        stack = stack.push(pinned);
    }

    container(stack)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
