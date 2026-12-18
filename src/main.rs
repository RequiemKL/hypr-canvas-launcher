use gtk4 as gtk;
use gtk::prelude::*;
use gtk::{gdk, glib, Application, ApplicationWindow, Button, CssProvider, Fixed, Image, Label, Orientation, Box};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use serde::Deserialize;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[derive(Deserialize)]
struct AppEntry {
    name: String,
    exec: String,
    icon: String,
    x: i32,
    y: i32,
}

#[derive(Deserialize)]
struct Config {
    apps: Vec<AppEntry>,
}

fn config_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config/hypr-canvas-launcher/apps.json")
}

fn css_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config/hypr-canvas-launcher/style.css")
}

fn load_config() -> Config {
    let path = config_path();
    let data = match fs::read_to_string(&path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("[warn] config not found: {} ({})", path.display(), e);
            return Config { apps: vec![] };
        }
    };
    serde_json::from_str(&data).unwrap_or_else(|e| {
        eprintln!("[warn] config parse error: {}", e);
        Config { apps: vec![] }
    })
}

fn build_ui(app: &Application) {
    let window = ApplicationWindow::builder()
        .application(app)
        .decorated(false)
        .default_width(1920)
        .default_height(1080)
        .build();

    // layer-shell
    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_anchor(Edge::Left, true);
    window.set_anchor(Edge::Right, true);
    window.set_anchor(Edge::Top, true);
    window.set_anchor(Edge::Bottom, true);
    window.set_namespace(Some("hypr-canvas-launcher"));
    window.set_keyboard_mode(KeyboardMode::Exclusive);

    // CSS
    let provider = CssProvider::new();
    let css = css_path();
    if css.exists() {
        provider.load_from_path(&css);
    }
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().unwrap(),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let fixed = Fixed::new();
    window.set_child(Some(&fixed));

    let config = load_config();
    for entry in config.apps {
        let btn = Button::new();
        btn.add_css_class("app-icon");

        let vbox = Box::new(Orientation::Vertical, 4);
        let icon = Image::from_icon_name(&entry.icon);
        icon.set_pixel_size(64);
        let label = Label::new(Some(&entry.name));
        label.add_css_class("app-label");

        vbox.append(&icon);
        vbox.append(&label);
        btn.set_child(Some(&vbox));

        let exec = entry.exec.clone();
        let win = window.clone();
        btn.connect_clicked(move |_| {
            let _ = Command::new("sh").arg("-c").arg(&exec).spawn();
            win.close();
        });

        fixed.put(&btn, entry.x as f64, entry.y as f64);
    }

    // Esc → close
    let key = gtk::EventControllerKey::new();
    let win = window.clone();
    key.connect_key_pressed(move |_, keyval, _, _| {
        if keyval == gdk::Key::Escape {
            win.close();
            return glib::Propagation::Stop;
        }
        glib::Propagation::Proceed
    });
    window.add_controller(key);

    window.present();
}

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("dev.furros.CanvasLauncher")
        .build();
    app.connect_activate(build_ui);
    app.run()
}
