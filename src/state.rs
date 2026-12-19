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
    pub dragging: Option<String>,
    pub drag_pos: iced::Point,
    pub drag_offset: iced::Vector,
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
            plus_animation: Animation::new(false)
                .duration(Duration::from_millis(200))
                .easing(animation::Easing::EaseOut)
                .go(false, Instant::now()),
            dragging: None,
            drag_pos: iced::Point::ORIGIN,
            drag_offset: iced::Vector::ZERO,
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
        Message::IconPress(id) => {
            // Запоминаем, какую иконку тащим, и смещение курсора
            let cfg = state.config.borrow();
            if let Some(app) = cfg.canvas.iter().find(|c| c.id == id) {
                state.dragging = Some(id);
                state.drag_offset = iced::Vector::new(
                    state.drag_pos.x - app.x as f32,
                    state.drag_pos.y - app.y as f32,
                );
            }
        }
        Message::DragMove(pos) => {
            state.drag_pos = pos;
        }
        Message::DragRelease => {
            if let Some(id) = state.dragging.take() {
                let new_x = (state.drag_pos.x - state.drag_offset.x).max(0.0) as i32;
                let new_y = (state.drag_pos.y - state.drag_offset.y).max(0.0) as i32;

                // Сначала проверяем коллизию по immutable borrow
                let collides = {
                    let cfg = state.config.borrow();
                    cfg.canvas.iter().any(|other| {
                        if other.id == id { return false; }
                        let dx = (new_x - other.x).abs();
                        let dy = (new_y - other.y).abs();
                        dx < 96 && dy < 96
                    })
                };

                // Если не пересекается — мутируем
                if !collides {
                    let mut cfg = state.config.borrow_mut();
                    if let Some(app) = cfg.canvas.iter_mut().find(|c| c.id == id) {
                        app.x = new_x;
                        app.y = new_y;
                        save_config(&cfg);
                    }
                }
            }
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
            let should_show = y >= 1080.0 - 40.0;
            if should_show != state.plus_visible {
                state.plus_visible = should_show;
                state.plus_animation = state.plus_animation.clone().go(should_show, Instant::now());
            }
            if y < 1080.0 - 80.0 && state.plus_visible {
                state.plus_visible = false;
                state.plus_animation = state.plus_animation.clone().go(false, Instant::now());
            }
        }
        Message::PanelBackgroundClick => state.panel_open = false,
        Message::Tick => {}
        Message::Close => return iced::exit(),
        _ => {}
    }
    Task::none()
}

pub fn subscription(_state: &Launcher) -> iced::Subscription<Message> {
    iced::Subscription::batch([
        iced::window::frames().map(|_| Message::Tick),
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
