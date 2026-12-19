use iced::widget::{container, mouse_area, space};
use iced::{Alignment, Background, Border, Color, Element, Length};
use iced_animate::widget::sized;
use iced_animate::{curves::SMOOTH, key, Motion};

use crate::state::{Launcher, Message};

pub fn view<'a>(state: &'a Launcher, motion: &'a Motion) -> Element<'a, Message> {
    let h_bar = container(space::horizontal())
        .width(24)
        .height(4)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgb(0.96, 0.92, 0.95))),
            ..Default::default()
        });
    let v_bar = container(space::horizontal())
        .width(4)
        .height(24)
        .style(|_theme| container::Style {
            background: Some(Background::Color(Color::from_rgb(0.96, 0.92, 0.95))),
            ..Default::default()
        });
    // Центрируем каждый слой в 24x24, чтобы stack наложил их крестом
    let h_bar_centered = container(h_bar).width(24).height(24).center_x(24).center_y(24);
    let v_bar_centered = container(v_bar).width(24).height(24).center_x(24).center_y(24);
    let cross = iced::widget::stack![h_bar_centered, v_bar_centered]
        .width(24)
        .height(24);

    let plus_btn = container(cross)
        .width(240)
        .height(56)
        .center_x(240)
        .center_y(56)
        .style(move |_theme| container::Style {
            background: Some(Background::Color(if state.hovered_plus {
                Color::from_rgba(0.45, 0.89, 0.91, 0.25)
            } else {
                Color::from_rgb(0.13, 0.09, 0.13)
            })),
            border: Border {
                color: Color::from_rgb(0.96, 0.92, 0.95),
                width: 2.0,
                radius: 14.0.into(),
            },
            ..Default::default()
        });

    let plus_area = mouse_area(plus_btn)
        .on_enter(Message::PlusEnter)
        .on_exit(Message::PlusExit)
        .on_press(Message::PlusClick);

    // Анимируемое смещение по Y: 0 (видна) → 56 (скрыта)
    let anim_y = motion.to(
        key!("plus_y"),
        SMOOTH,
        if state.plus_visible { 0.0 } else { 56.0 },
    );

    // sized() с offset_y — сдвигает отрисовку, не меняя layout
    let animated = sized(plus_area)
        .offset_y(anim_y);

    // Обрезаем снизу, чтобы кнопка "уезжала" за край
    container(animated)
        .width(Length::Fill)
        .height(Length::Fixed(56.0))
        .center_x(Length::Fill)
        .clip(true)
        .into()
}
