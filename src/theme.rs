use crate::ansi::Ansi;
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use yaml_rust2::{Yaml, YamlLoader};

// The terminal's own colors, in the order of their ANSI codes.
const TERMINAL_COLORS: [&str; 16] = [
    "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
    "bright_black", "bright_red", "bright_green", "bright_yellow",
    "bright_blue", "bright_magenta", "bright_cyan", "bright_white",
];

/// The parameters of an ANSI color code, such as `1;34`. Empty means unstyled.
#[derive(Clone, Debug, PartialEq)]
pub struct Style(String);

impl Style {
    pub fn paint(&self, text: &str) -> String {
        if self.0.is_empty() {
            return text.to_string();
        }
        format!("{}{}{}", Ansi::esc(&format!("{}m", self.0)), text, Ansi::esc("0m"))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub topline: Style,
    pub text: Style,
    pub matched: Style,
    pub selected: Style,
}

impl Default for Theme {
    fn default() -> Self {
        Theme {
            topline: Style(String::new()),
            text: Style(String::new()),
            matched: Style("34".to_string()),
            selected: Style("7".to_string()),
        }
    }
}

impl Theme {
    /// The theme named in `config.yml`, or the default theme if there is none.
    pub fn from_config() -> Result<Theme, String> {
        let path = match config_directory() {
            Ok(directory) => directory.join("config.yml"),
            Err(_) => return Ok(Theme::default()),
        };
        let theme = match fs::read_to_string(&path) {
            Ok(source) => configured_theme(&source),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e.to_string()),
        };
        theme
            .and_then(|name| name.map_or_else(|| Ok(Theme::default()), |name| Theme::load(&name)))
            .map_err(|e| format!("{}: {}", path.display(), e))
    }

    pub fn load(name: &str) -> Result<Theme, String> {
        let path = config_directory()?.join("themes").join(format!("{}.yml", name));
        fs::read_to_string(&path)
            .map_err(|e| e.to_string())
            .and_then(|source| Theme::parse(&source))
            .map_err(|e| format!("{}: {}", path.display(), e))
    }

    /// Items that the theme leaves out keep their default style.
    pub fn parse(source: &str) -> Result<Theme, String> {
        let documents = YamlLoader::load_from_str(source).map_err(|e| e.to_string())?;
        let items = entries(documents.first().unwrap_or(&Yaml::Null))?;
        let colors = match items.iter().find(|(item, _)| *item == "colors") {
            Some((_, colors)) => entries(colors).map_err(|e| format!("colors: {}", e))?,
            None => Vec::new(),
        };

        let mut theme = Theme::default();
        for (item, value) in items {
            let style = match item {
                "colors" => continue,
                "topline" => &mut theme.topline,
                "text" => &mut theme.text,
                "matched" => &mut theme.matched,
                "selected" => &mut theme.selected,
                _ => return Err(format!("unknown item '{}'", item)),
            };
            *style = parse_style(value, &colors).map_err(|e| format!("{}: {}", item, e))?;
        }
        Ok(theme)
    }
}

fn config_directory() -> Result<PathBuf, String> {
    env::var_os("XDG_CONFIG_HOME")
        .filter(|directory| !directory.is_empty())
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .map(|config| config.join("icepick"))
        .ok_or_else(|| "HOME is not set".to_string())
}

fn configured_theme(source: &str) -> Result<Option<String>, String> {
    let documents = YamlLoader::load_from_str(source).map_err(|e| e.to_string())?;
    let mut theme = None;
    for (option, value) in entries(documents.first().unwrap_or(&Yaml::Null))? {
        match option {
            "theme" => theme = Some(text(value).map_err(|e| format!("theme: {}", e))?.to_string()),
            _ => return Err(format!("unknown option '{}'", option)),
        }
    }
    Ok(theme)
}

fn entries(yaml: &Yaml) -> Result<Vec<(&str, &Yaml)>, String> {
    match yaml {
        Yaml::Null => Ok(Vec::new()),
        Yaml::Hash(hash) => hash.iter().map(|(key, value)| Ok((text(key)?, value))).collect(),
        _ => Err("expected 'name: value' entries".to_string()),
    }
}

fn text(yaml: &Yaml) -> Result<&str, String> {
    // Without quotes, YAML reads a color such as 001100 as a number.
    yaml.as_str().ok_or_else(|| "expected text; put quotes around values such as '001100'".to_string())
}

fn parse_style(yaml: &Yaml, colors: &[(&str, &Yaml)]) -> Result<Style, String> {
    let mut codes = Vec::new();
    for (property, value) in entries(yaml)? {
        match property {
            "foreground" => codes.push(parse_color(text(value)?, colors, 30)?),
            "background" => codes.push(parse_color(text(value)?, colors, 40)?),
            "font-style" => {
                for font_style in text(value)?.split_whitespace() {
                    let code = match font_style {
                        "regular" => continue,
                        "bold" => "1",
                        "faint" => "2",
                        "italic" => "3",
                        "underline" => "4",
                        "reverse" => "7",
                        _ => return Err(format!("unknown font-style '{}'", font_style)),
                    };
                    codes.push(code.to_string());
                }
            }
            _ => return Err(format!("unknown property '{}'", property)),
        }
    }
    Ok(Style(codes.join(";")))
}

/// `base` is the ANSI code of black: 30 for the foreground, 40 for the background.
fn parse_color(name: &str, colors: &[(&str, &Yaml)], base: usize) -> Result<String, String> {
    let color = match colors.iter().find(|(defined, _)| *defined == name) {
        Some((_, value)) => text(value)?,
        None => name,
    };
    if let Some(index) = TERMINAL_COLORS.iter().position(|known| *known == color) {
        // The bright colors start at 90 and 100 instead of 30 and 40.
        let code = if index < 8 { base + index } else { base + 60 + index - 8 };
        return Ok(code.to_string());
    }
    let hex = color.strip_prefix('#').unwrap_or(color);
    match u32::from_str_radix(hex, 16) {
        Ok(rgb) if hex.len() == 6 && !hex.starts_with('+') => {
            Ok(format!("{};2;{};{};{}", base + 8, rgb >> 16, (rgb >> 8) & 0xff, rgb & 0xff))
        }
        _ => Err(format!("unknown color '{}'", color)),
    }
}
