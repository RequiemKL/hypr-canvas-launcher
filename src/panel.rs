use iced::widget::{container, mouse_area, scrollable, text, Column};
use iced::{Background, Border, Color, Element, Length};

use crate::state::{Launcher, Message};

pub fn view<'a>(state: &'a Launcher) -> Element<'a, Message> {
    let mut list = Column::new().spacing(2);
    for app in &state.apps {
        let hovered = state.hovered_row.as_deref() == Some(app.id.as_str());
        let row = container(text(&app.name).size(13).color(Color::from_rgb(0.96, 0.92, 0.95)))
            .padding([6, 12])
            .width(Length::Fill)
            .style(move |_theme| container::Style {
                background: Some(Background::Color(if hovered {
                    Color::from_rgba(0.45, 0.89, 0.91, 0.14)
                } else {
                    Color::TRANSPARENT
                })),
                border: Border {
                    radius: 8.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            });

        let row_area = mouse_area(row)
            .on_enter(Message::RowEnter(app.id.clone()))
            .on_exit(Message::RowExit(app.id.clone()))
            .on_press(Message::RowClick(app.id.clone()));

        list = list.push(row_area);
    }

    // scrollable::Style без Default — заполняем все поля явно
    let scroll_style = |_theme: &iced::Theme, _status: scrollable::Status| scrollable::Style {
        container: container::Style {
            background: Some(Background::Color(Color::TRANSPARENT)),
            ..Default::default()
        },
        vertical_rail: scrollable::Rail {
            background: Some(Background::Color(Color::from_rgba(0.45, 0.89, 0.91, 0.15))),
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            scroller: scrollable::Scroller {
                background: Background::Color(Color::from_rgba(0.45, 0.89, 0.91, 0.5)),
                border: Border {
                    radius: 4.0.into(),
                    ..Default::default()
                },
            },
        },
        horizontal_rail: scrollable::Rail {
            background: Some(Background::Color(Color::from_rgba(0.45, 0.89, 0.91, 0.15))),
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            scroller: scrollable::Scroller {
                background: Background::Color(Color::from_rgba(0.45, 0.89, 0.91, 0.5)),
                border: Border {
                    radius: 4.0.into(),
                    ..Default::default()
                },
            },
        },
        gap: None,
        auto_scroll: scrollable::AutoScroll {
            background: Background::Color(Color::from_rgba(0.13, 0.09, 0.13, 0.9)),
            border: Border {
                radius: 4.0.into(),
                ..Default::default()
            },
            shadow: iced::Shadow {
                color: Color::BLACK,
                offset: iced::Vector::ZERO,
                blur_radius: 4.0,
            },
            icon: Color::from_rgb(0.96, 0.92, 0.95),
        },
    };

    let list_scroll = scrollable(list)
        .height(Length::Fixed(300.0))
        .style(scroll_style);

    container(list_scroll)
        .width(400)
        .height(300)
        .padding(16)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.13, 0.09, 0.13, 0.96))),
            border: Border {
                color: Color::from_rgba(0.45, 0.89, 0.91, 0.25),
                width: 1.0,
                radius: 14.0.into(),
            },
            ..Default::default()
        })
        .into()
}
