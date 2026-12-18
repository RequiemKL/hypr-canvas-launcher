# hypr-canvas-launcher

A fullscreen blurred canvas launcher for Hyprland. Icons float freely on the canvas — you choose which apps appear and where they sit.

Made with 🐾 for FurrOS and other Wayland compositors.

## Features
- Fullscreen layer-shell window with blur
- Absolute positioning of icons via `config/apps.json`
- FurrOS color palette (`#211820` / `#f6eaf2` / `#73e4e7`)
- Launch apps on click; close with `Esc`

## Requirements
- Hyprland
- Python 3 + PyGObject (`python-gobject`)
- `gtk4-layer-shell`

## Install
```bash
yay -S --needed python-gobject gtk4-layer-shell
git clone https://github.com/RequiemKL/hypr-canvas-launcher.git
cd hypr-canvas-launcher
mkdir -p ~/.config/hypr-canvas-launcher
cp config/apps.json ~/.config/hypr-canvas-launcher/apps.json
cp style.css ~/.config/hypr-canvas-launcher/style.css
