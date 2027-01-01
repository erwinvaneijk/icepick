extern crate clap;
extern crate icepick;

use clap::{Arg, Command};
use std::io;
use std::io::BufRead;
use std::process;

use icepick::screen::Screen;
use icepick::theme::Theme;

#[allow(dead_code)]
fn main() {
    let (initial_query, theme) = parse_options();
    let lines = read_lines(io::stdin().lock());
    let mut screen = Screen::new().unwrap_or_else(|e| fail(&format!("cannot open the terminal: {}", e)));
    screen.theme = theme;

    let result = screen.run_search(lines, initial_query);
    screen.move_cursor_to_end();
    screen.reset();
    println!("{}", result.unwrap_or_default());
}

fn fail(message: &str) -> ! {
    eprintln!("error: {}", message);
    process::exit(1)
}

fn parse_options() -> (Option<String>, Theme) {
    let mut options = Command::new("icepick")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Reads lines from standard input, lets you pick one and prints it")
        .arg(
            Arg::new("search")
                .short('s')
                .long("search")
                .value_name("QUERY")
                .allow_hyphen_values(true)
                .help("Start with this search query"),
        )
        .arg(
            Arg::new("theme")
                .short('t')
                .long("theme")
                .value_name("NAME")
                .value_parser(Theme::load)
                .help("Use the colors from ~/.config/icepick/themes/<NAME>.yml"),
        )
        .get_matches();

    let theme = options
        .remove_one("theme")
        .unwrap_or_else(|| Theme::from_config().unwrap_or_else(|e| fail(&e)));
    (options.remove_one("search"), theme)
}

// shortcut: invalid UTF-8 is replaced by U+FFFD, also in the output; keep the raw bytes if such names must be usable.
fn read_lines<R: BufRead>(reader: R) -> Vec<String> {
    reader
        .split(b'\n')
        .map(|line| String::from_utf8_lossy(&line.unwrap()).trim().to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::read_lines;

    #[test]
    fn reads_lines_that_are_not_valid_utf8() {
        let lines = read_lines(&b"one\r\ncaf\xe9\n\nlast"[..]);
        assert_eq!(lines, ["one", "caf\u{fffd}", "", "last"]);
    }
}
