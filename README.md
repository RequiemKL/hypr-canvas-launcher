hypr-canvas-launcher

A fullscreen blurred canvas launcher for Hyprland on Wayland.
Icons float freely on the canvas — you choose which apps appear, where they sit, and how they look.

Made with 🐾 for FurrOS and other Wayland compositors.
Features

    Canvas with floating icons — absolute positioning via apps.json, drag-and-drop to rearrange

    Collision avoidance — icons snap back if they would overlap

    Right-click context menu — change icon or delete it

    Slide-up + button — appears when the cursor hits the bottom edge; click to open the app list

    App list — scrollable, styled in FurrOS palette; click an item to add it to the canvas

    FurrOS palette — #211820 / #f6eaf2 / #73e4e7

    Layer-shell + blur — fullscreen overlay with Hyprland layer_rule

    Esc closes the launcher

    Persistent layout — icon positions saved to ~/.config/hypr-canvas-launcher/apps.json

Requirements

    Hyprland (Wayland)

    Rust (edition 2021)

    hicolor-icon-theme for app icons

Arch Linux

sudo pacman -S --needed rust cargo hicolor-icon-theme
Install

git clone https://github.com/RequiemKL/hypr-canvas-launcher.git
cd hypr-canvas-launcher
cargo build --release

Optional: copy binary to PATH

sudo cp target/release/hypr-canvas-launcher /usr/local/bin/
Configuration

Config path:

~/.config/hypr-canvas-launcher/apps.json

Example:

{
"canvas": [
{ "id": "kitty", "name": "Kitty", "exec": "kitty", "icon": "utilities-terminal", "x": 300, "y": 300 },
{ "id": "firefox", "name": "Firefox", "exec": "firefox", "icon": "firefox", "x": 500, "y": 300 }
],
"panel": { "enabled": true, "hover_zone_px": 40, "height": 140 }
}
Hyprland bind

In ~/.config/hypr/hyprland.lua:

hl.bind("SUPER + ALT + L", hl.dsp.exec_cmd("~/projects/hypr-canvas-launcher/target/release/hypr-canvas-launcher"))

Or with Super_L + Alt_L + release flag:

hl.bind("Super_L + Alt_L", hl.dsp.exec_cmd("~/projects/hypr-canvas-launcher/target/release/hypr-canvas-launcher"), { release = true })
Blur

hl.layer_rule({
match = { namespace = "hypr-canvas-launcher" },
blur = true,
ignore_alpha = 0.9,
})
Usage
Action	Result
Super + Alt + L	Launch the canvas launcher
Esc	Close the launcher
Hover bottom 40px	Show the + button
Click +	Open the app list
Click an item in the list	Add it to the canvas
Drag an icon	Move it (collision-aware)
Click an icon	Launch the app
Right-click an icon	Context menu: change icon / delete
Screenshots

Coming soon — add a screenshot of the canvas with a few icons.
Tech stack

    Rust + iced 0.14 (GPU-rendered GUI)

    iced_layershell — layer-shell for Hyprland

    iced_animate / iced_anim — animations

    tux-icons — icon lookup by name

    serde / serde_json — config

FurrOS

This launcher was built for FurrOS — an Arch-based distro with a Hyprland + Wayland stack.
Color palette: #211820 (background), #f6eaf2 (text), #73e4e7 (accent).
License

GPL-3.0
