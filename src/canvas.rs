use iced::widget::{container, mouse_area, image, svg, text, Column};
use iced::{Alignment, Background, Border, Color, Element, Length};
use tux_icons::icon_fetcher::IconFetcher;

use crate::state::{Launcher, Message};

pub fn view<'a>(state: &'a Launcher) -> Element<'a, Message> {
    let mut canvas = Column::new().spacing(8);
    let cfg = state.config.borrow();
    let fetcher = IconFetcher::new();

    for entry in &cfg.canvas {
        let hovered = state.hovered_icon.as_deref() == Some(entry.id.as_str());
        let is_dragging = state.dragging.as_deref() == Some(entry.id.as_str());

        let icon_path = fetcher.get_icon_path(&entry.icon);
        let icon_element: Element<Message> = if let Some(path) = icon_path {
            let path_str = path.to_string_lossy().to_string();
            if path_str.ends_with(".svg") {
                svg(svg::Handle::from_path(&path_str)).width(64).height(64).into()
            } else {
                image(image::Handle::from_path(&path_str)).width(64).height(64).into()
            }
        } else {
            text("🔥").size(48).into()
        };

        let styled = container(icon_element)
            .width(96)
            .height(96)
            .center_x(96)
            .center_y(96)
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
            .on_press(Message::IconPress(entry.id.clone()));

        canvas = canvas.push(icon_area);
    }

    canvas.into()
}
