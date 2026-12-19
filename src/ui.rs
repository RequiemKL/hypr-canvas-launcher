use gtk4 as gtk;
use gtk::prelude::*;
use gtk::{
    gdk, glib, Application, ApplicationWindow, Button, CssProvider, DropTarget, EventControllerKey,
    EventControllerMotion, Fixed, Label, Revealer, RevealerTransitionType,
};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::RefCell;
use std::rc::Rc;

use crate::canvas::make_canvas_item;
use crate::config::{load_config, save_config, CanvasApp, Config};
use crate::desktop::scan_desktop_apps;
use crate::panel::build_panel;

fn css_dir() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    std::path::PathBuf::from(home).join(".config/hypr-canvas-launcher/css")
}

pub fn build_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .decorated(false)
        .build();

    if std::env::var("NO_LAYER_SHELL").is_err() {
        window.init_layer_shell();
        window.set_layer(Layer::Overlay);
        window.set_anchor(Edge::Left, true);
        window.set_anchor(Edge::Right, true);
        window.set_anchor(Edge::Top, true);
        window.set_anchor(Edge::Bottom, true);
        window.set_namespace(Some("hypr-canvas-launcher"));
        window.set_keyboard_mode(KeyboardMode::Exclusive);
        window.set_exclusive_zone(-1);
    }

    let provider = CssProvider::new();
    let dir = css_dir();
    eprintln!("[debug] loading CSS from dir {:?}, exists={}", dir, dir.exists());
    if dir.exists() {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|s| s.to_str()) == Some("css") {
                    eprintln!("[debug] loading CSS: {:?}", p);
                    provider.load_from_path(&p);
                }
            }
        }
    }
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().unwrap(),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_USER,
    );

    let config = Rc::new(RefCell::new(load_config()));

    let overlay = gtk::Overlay::new();
    overlay.add_css_class("root-overlay");
    overlay.set_vexpand(true);
    overlay.set_hexpand(true);
    window.set_child(Some(&overlay));

    let fixed = Fixed::new();
    fixed.add_css_class("root-canvas");
    fixed.set_vexpand(true);
    fixed.set_hexpand(true);
    overlay.set_child(Some(&fixed));

    // Плашка +
    let plus_revealer = Revealer::new();
    plus_revealer.set_transition_type(RevealerTransitionType::SlideUp);
    plus_revealer.set_transition_duration(150);
    plus_revealer.set_reveal_child(false);
    plus_revealer.set_halign(gtk::Align::Center);
    plus_revealer.set_valign(gtk::Align::End);
    plus_revealer.set_margin_bottom(12);

    let plus_btn = Button::new();
    plus_btn.set_can_focus(true);
    plus_btn.set_can_target(true);
    plus_btn.add_css_class("plus-button");
    let plus_label = Label::new(Some("+"));
    plus_label.add_css_class("plus-label");
    plus_btn.set_child(Some(&plus_label));
    plus_revealer.set_child(Some(&plus_btn));

    // Панель списка
    let revealer = Revealer::new();
    revealer.set_transition_type(RevealerTransitionType::SlideUp);
    revealer.set_transition_duration(250);
    revealer.set_reveal_child(false);
    revealer.set_size_request(400, 300);
    revealer.add_css_class("revealer-panel");
    revealer.set_halign(gtk::Align::Center);
    revealer.set_valign(gtk::Align::Center);
    overlay.add_overlay(&revealer);
    overlay.add_overlay(&plus_revealer);

    // Клик по +
    let revealer_for_plus = revealer.clone();
    plus_btn.connect_clicked(move |_| {
        let current = revealer_for_plus.reveals_child();
        revealer_for_plus.set_reveal_child(!current);
    });

    let all_apps = scan_desktop_apps();

    // Холст
    {
        let cfg = config.borrow();
        for entry in &cfg.canvas {
            make_canvas_item(entry.clone(), &fixed, &config, &window);
        }
    }

    // Панель
    let _panel_box = build_panel(&revealer, &all_apps, &fixed, &config, &window);

    // DropTarget на холсте
    {
        let dt = DropTarget::new(glib::Type::STRING, gdk::DragAction::COPY);
        let config_for_drop = config.clone();
        let fixed_for_drop = fixed.clone();
        let window_for_drop = window.clone();
        dt.connect_drop(move |_, value, x, y| {
            if let Ok(s) = value.get::<String>() {
                if let Ok(mut e) = serde_json::from_str::<CanvasApp>(&s) {
                    e.x = x as i32;
                    e.y = y as i32;
                    make_canvas_item(e.clone(), &fixed_for_drop, &config_for_drop, &window_for_drop);
                    let mut cfg = config_for_drop.borrow_mut();
                    if !cfg.canvas.iter().any(|c| c.id == e.id) {
                        cfg.canvas.push(e);
                        save_config(&cfg);
                    }
                    return true;
                }
            }
            false
        });
        fixed.add_controller(dt);
    }

    // Esc
    let key = EventControllerKey::new();
    let win = window.clone();
    key.connect_key_pressed(move |_, keyval, _, _| {
        if keyval == gdk::Key::Escape {
            win.close();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    window.add_controller(key);

    // Motion
    let motion = EventControllerMotion::new();
    let plus_for_motion = plus_revealer.clone();
    motion.connect_motion(move |_, _x, y| {
        if y >= (1080 - 40) as f64 {
            plus_for_motion.set_reveal_child(true);
        } else if y < (1080 - 80) as f64 {
            plus_for_motion.set_reveal_child(false);
        }
    });
    let plus_for_leave = plus_revealer.clone();
    motion.connect_leave(move |_| {
        plus_for_leave.set_reveal_child(false);
    });
    window.add_controller(motion);


    window.present();
}
