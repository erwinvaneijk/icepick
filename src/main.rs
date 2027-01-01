extern crate clap;
extern crate icepick;

use clap::{Arg, Command};
use std::io;
use std::io::{BufRead, Write};
use std::process;

use icepick::screen::Screen;
use icepick::theme::Theme;

#[allow(dead_code)]
fn main() {
    let (initial_query, theme) = parse_options();
    let lines = read_lines(io::stdin().lock());
    // File names may not be valid UTF-8: show and search them as text, but print the original bytes.
    let texts: Vec<String> = lines.iter().map(|line| displayed(line)).collect();
    let mut screen = Screen::new().unwrap_or_else(|e| fail(&format!("cannot open the terminal: {}", e)));
    screen.theme = theme;

    let selected = screen.run_search(&texts, initial_query);
    screen.move_cursor_to_end();
    screen.reset();

    // The usual exit code after Ctrl-C.
    let selected = selected.unwrap_or_else(|_| process::exit(130));
    let mut line = selected.map(|index| lines[index].clone()).unwrap_or_default();
    line.push(b'\n');
    io::stdout()
        .write_all(&line)
        .unwrap_or_else(|e| fail(&format!("cannot print the selection: {}", e)));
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
        .after_help("Keys:
  Up, Ctrl-P         Previous line
  Down, Ctrl-N       Next line
  Page Up, Ctrl-B    Previous page
  Page Down, Ctrl-F  Next page
  Enter              Pick the selected line
  Ctrl-C             Stop without picking a line")
        .get_matches();

    let theme = options
        .remove_one("theme")
        .unwrap_or_else(|| Theme::from_config().unwrap_or_else(|e| fail(&e)));
    (options.remove_one("search"), theme)
}

fn displayed(line: &[u8]) -> String {
    // A tab takes up to eight columns, which would make long lines wrap.
    String::from_utf8_lossy(line).replace('\t', " ")
}

fn read_lines<R: BufRead>(reader: R) -> Vec<Vec<u8>> {
    reader
        .split(b'\n')
        .map(|line| {
            let mut line = line.unwrap();
            // Windows line ending
            if line.ends_with(b"\r") {
                line.pop();
            }
            line
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{displayed, read_lines};

    #[test]
    fn keeps_spaces_around_a_line() {
        let lines = read_lines(&b" one \n\ttwo\t\r\n"[..]);
        assert_eq!(lines, [&b" one "[..], b"\ttwo\t"]);
    }

    #[test]
    fn displays_any_line_as_text_without_tabs() {
        assert_eq!(displayed(b"\ta\tcaf\xe9 "), " a caf\u{fffd} ");
    }

    #[test]
    fn keeps_the_bytes_of_lines_that_are_not_valid_utf8() {
        let lines = read_lines(&b"one\r\ncaf\xe9\n\nlast"[..]);
        assert_eq!(lines, [&b"one"[..], b"caf\xe9", b"", b"last"]);
    }
}
