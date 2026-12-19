use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub struct DesktopApp {
    pub id: String,
    pub name: String,
    pub exec: String,
    pub icon: String,
}

fn parse_desktop_file(path: &Path) -> Option<DesktopApp> {
    let content = fs::read_to_string(path).ok()?;
    let mut name = None;
    let mut exec = None;
    let mut icon = None;
    let mut no_display = false;
    let mut in_desktop = false;

    for line in content.lines() {
        let line = line.trim();
        if line == "[Desktop Entry]" {
            in_desktop = true;
            continue;
        }
        if line.starts_with('[') && line != "[Desktop Entry]" {
            in_desktop = false;
            continue;
        }
        if !in_desktop {
            continue;
        }
        if let Some(v) = line.strip_prefix("Name=") {
            if name.is_none() { name = Some(v.to_string()); }
        } else if let Some(v) = line.strip_prefix("Exec=") {
            if exec.is_none() { exec = Some(v.to_string()); }
        } else if let Some(v) = line.strip_prefix("Icon=") {
            if icon.is_none() { icon = Some(v.to_string()); }
        } else if line == "NoDisplay=true" {
            no_display = true;
        }
    }

    if no_display { return None; }
    let name = name?;
    let exec = exec?;
    let icon = icon.unwrap_or_else(|| "application-x-executable".into());
    let id = path.file_stem()?.to_string_lossy().to_string();
    Some(DesktopApp { id, name, exec, icon })
}

pub fn scan_desktop_apps() -> Vec<DesktopApp> {
    let mut dirs = vec![
        PathBuf::from("/usr/share/applications"),
        PathBuf::from("/usr/local/share/applications"),
    ];
    if let Ok(home) = std::env::var("HOME") {
        dirs.push(PathBuf::from(&home).join(".local/share/applications"));
    }

    let mut apps = Vec::new();
    let mut seen: HashMap<String, ()> = HashMap::new();
    for dir in dirs {
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|s| s.to_str()) == Some("desktop") {
                    if let Some(app) = parse_desktop_file(&p) {
                        if !seen.contains_key(&app.id) {
                            seen.insert(app.id.clone(), ());
                            apps.push(app);
                        }
                    }
                }
            }
        }
    }
    apps.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    apps
}
