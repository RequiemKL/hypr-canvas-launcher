use iced::animation::{self, Animation};
use iced::event::{self, Event};
use iced::keyboard::{self, Key};
use iced::mouse;
use iced::Task;
use iced_layershell::to_layer_message;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::config::{load_config, save_config, CanvasApp, Config};
use iced_animate::Motion;
use iced_anim::{Animated, Event as AnimEvent};
use iced_anim::transition::Easing;
use crate::desktop::{scan_desktop_apps, DesktopApp};

pub struct Launcher {
    pub motion: Motion,
    pub config: Rc<RefCell<Config>>,
    pub apps: Vec<DesktopApp>,
    pub hovered_icon: Option<String>,
    pub hovered_plus: bool,
    pub hovered_row: Option<String>,
    pub panel_open: bool,
    pub plus_visible: bool,
    pub plus_animation: Animation<bool>,
    pub plus_y: Animated<f32>,
    pub dragging: Option<String>,
    pub drag_pos: iced::Point,
    pub drag_offset: iced::Vector,
    pub drag_origin: Option<(i32, i32)>,
    pub pressed_id: Option<String>,
    pub press_pos: iced::Point,
    pub context_menu: Option<(String, iced::Point)>,
    pub context_menu_pos: iced::Point,
}

impl Launcher {
    pub fn new() -> Self {
        let config = Rc::new(RefCell::new(load_config()));
        let apps = scan_desktop_apps();
        Self {
            motion: Motion::new(),
            config,
            apps,
            hovered_icon: None,
            hovered_plus: false,
            hovered_row: None,
            panel_open: false,
            plus_visible: false,
            plus_y: Animated::transition(1080.0, Easing::EASE),
            plus_animation: Animation::new(false)
                .duration(Duration::from_millis(200))
                .easing(animation::Easing::EaseOut)
                .go(false, Instant::now()),
            dragging: None,
            drag_pos: iced::Point::ORIGIN,
            drag_offset: iced::Vector::ZERO,
            drag_origin: None,
            pressed_id: None,
            press_pos: iced::Point::ORIGIN,
            context_menu: None,
            context_menu_pos: iced::Point::ORIGIN,
        }
    }
}

#[to_layer_message]
#[derive(Debug, Clone)]
pub enum Message {
    IconEnter(String),
    IconExit(String),
    IconClick(String),
    IconPress(String),
    IconRightClick(String, iced::Point),
    CloseContextMenu,
    ContextMenuChangeIcon(String),
    ContextMenuDelete(String),
    DragMove(iced::Point),
    DragRelease,
    PlusEnter,
    PlusExit,
    PlusClick,
    RowEnter(String),
    RowExit(String),
    RowClick(String),
    PanelBackgroundClick,
    MouseMove(f32),
    Tick,
    UpdatePlusY(AnimEvent<f32>),
    Close,
}

pub fn update(state: &mut Launcher, message: Message) -> Task<Message> {
    match message {
        Message::IconEnter(id) => state.hovered_icon = Some(id),
        Message::IconExit(id) => {
            if state.hovered_icon.as_deref() == Some(id.as_str()) {
                state.hovered_icon = None;
            }
        }
        Message::IconRightClick(id, pos) => {
            state.context_menu = Some((id, pos));
            state.context_menu_pos = pos;
        }
        Message::CloseContextMenu => {
            state.context_menu = None;
        }
        Message::ContextMenuChangeIcon(id) => {
            // TODO: диалог смены иконки (позже)
            eprintln!("[debug] change icon for {}", id);
            state.context_menu = None;
        }
        Message::ContextMenuDelete(id) => {
            let mut cfg = state.config.borrow_mut();
            cfg.canvas.retain(|c| c.id != id);
            save_config(&cfg);
            state.context_menu = None;
        }
        Message::IconPress(id) => {
            // Только запоминаем, что нажали на иконку. Драг начнётся,
            // когда курсор сдвинется больше чем на 8px (см. DragMove).
            state.pressed_id = Some(id);
            state.press_pos = state.drag_pos;
        }
        Message::DragMove(pos) => {
            state.drag_pos = pos;
            // Обновляем plus_visible по y-координате
            let y = pos.y;
            let should_show = y >= 1080.0 - 40.0;
            if should_show != state.plus_visible {
                state.plus_visible = should_show;
                state.plus_y.set_target(if should_show { 1024.0 } else { 1080.0 });
            }
            if y < 1080.0 - 80.0 && state.plus_visible {
                state.plus_visible = false;
                state.plus_y.set_target(1080.0);
            }

            // Если есть нажатая иконка, но драг ещё не начат — проверяем порог 8px
            if let Some(ref id) = state.pressed_id {
                if state.dragging.is_none() {
                    let dx = pos.x - state.press_pos.x;
                    let dy = pos.y - state.press_pos.y;
                    if dx * dx + dy * dy > 64.0 {
                        // Порог пройден — начинаем драг
                        state.dragging = Some(id.clone());
                        let cfg = state.config.borrow();
                        if let Some(app) = cfg.canvas.iter().find(|c| c.id == *id) {
                            state.drag_origin = Some((app.x, app.y));
                            state.drag_offset = iced::Vector::new(
                                pos.x - app.x as f32,
                                pos.y - app.y as f32,
                            );
                        }
                    }
                }
            }

            // Если тащим — обновляем позицию для отрисовки
            if let Some(ref id) = state.dragging {
                let mut cfg = state.config.borrow_mut();
                if let Some(app) = cfg.canvas.iter_mut().find(|c| c.id == *id) {
                    let nx = (pos.x - state.drag_offset.x).max(0.0) as i32;
                    let ny = (pos.y - state.drag_offset.y).max(0.0) as i32;
                    app.x = nx;
                    app.y = ny;
                }
            }
        }
        Message::DragRelease => {
            // Если драг не начался, но была нажата иконка — это КЛИК
            if state.dragging.is_none() {
                if let Some(id) = state.pressed_id.take() {
                    // Запускаем приложение
                    let exec = {
                        let cfg = state.config.borrow();
                        cfg.canvas.iter().find(|c| c.id == id).map(|c| c.exec.clone())
                    };
                    if let Some(exec) = exec {
                        let _ = std::process::Command::new("sh").arg("-c").arg(&exec).spawn();
                        return iced::exit();
                    }
                }
                return Task::none();
            }

            if let Some(id) = state.dragging.take() {
                let new_x = (state.drag_pos.x - state.drag_offset.x).max(0.0) as i32;
                let new_y = (state.drag_pos.y - state.drag_offset.y).max(0.0) as i32;

                let collides = {
                    let cfg = state.config.borrow();
                    cfg.canvas.iter().any(|other| {
                        if other.id == id { return false; }
                        let dx = (new_x - other.x).abs();
                        let dy = (new_y - other.y).abs();
                        dx < 144 && dy < 144
                    })
                };

                if collides {
                    // Откат к оригинальной позиции
                    if let Some((ox, oy)) = state.drag_origin.take() {
                        let mut cfg = state.config.borrow_mut();
                        if let Some(app) = cfg.canvas.iter_mut().find(|c| c.id == id) {
                            app.x = ox;
                            app.y = oy;
                        }
                    }
                } else {
                    let mut cfg = state.config.borrow_mut();
                    if let Some(app) = cfg.canvas.iter_mut().find(|c| c.id == id) {
                        app.x = new_x;
                        app.y = new_y;
                        save_config(&cfg);
                    }
                }
                state.drag_origin = None;
            }
            state.pressed_id = None;
        }
        Message::IconClick(id) => {
            let exec = {
                let cfg = state.config.borrow();
                cfg.canvas.iter().find(|c| c.id == id).map(|c| c.exec.clone())
            };
            if let Some(exec) = exec {
                let _ = std::process::Command::new("sh").arg("-c").arg(&exec).spawn();
                return iced::exit();
            }
        }
        Message::PlusEnter => state.hovered_plus = true,
        Message::PlusExit => state.hovered_plus = false,
        Message::PlusClick => state.panel_open = !state.panel_open,
        Message::RowEnter(id) => state.hovered_row = Some(id),
        Message::RowExit(id) => {
            if state.hovered_row.as_deref() == Some(id.as_str()) {
                state.hovered_row = None;
            }
        }
        Message::RowClick(id) => {
            if let Some(app) = state.apps.iter().find(|a| a.id == id) {
                let mut cfg = state.config.borrow_mut();
                if !cfg.canvas.iter().any(|c| c.id == app.id) {
                    cfg.canvas.push(CanvasApp {
                        id: app.id.clone(),
                        name: app.name.clone(),
                        exec: app.exec.clone(),
                        icon: app.icon.clone(),
                        x: 200,
                        y: 200,
                    });
                    save_config(&cfg);
                }
                state.panel_open = false;
            }
        }
        Message::MouseMove(y) => {
            eprintln!("[debug] MouseMove y={}, plus_visible={}", y, state.plus_visible);
            let should_show = y >= 1080.0 - 40.0;
            if should_show != state.plus_visible {
                state.plus_visible = should_show;
                state.plus_y.set_target(if should_show { 1024.0 } else { 1080.0 });
            }
            if y < 1080.0 - 80.0 && state.plus_visible {
                state.plus_visible = false;
                state.plus_animation = state.plus_animation.clone().go(false, Instant::now());
            }
        }
        Message::PanelBackgroundClick => state.panel_open = false,
        Message::UpdatePlusY(event) => state.plus_y.update(event),
        Message::Tick => {}
        Message::Close => return iced::exit(),
        _ => {}
    }
    Task::none()
}

pub fn subscription(_state: &Launcher) -> iced::Subscription<Message> {
    iced::Subscription::batch([
        keyboard::listen().filter_map(|event| match event {
            keyboard::Event::KeyPressed { key, .. } => match key {
                Key::Named(keyboard::key::Named::Escape) => Some(Message::Close),
                _ => None,
            },
            _ => None,
        }),
        event::listen_with(|event, _status, _window| match event {
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                Some(Message::DragMove(position))
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                Some(Message::DragRelease)
            }
            _ => None,
        }),
    ])
}
