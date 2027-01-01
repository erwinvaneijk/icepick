extern crate getopts;
extern crate icepick;

use getopts::Options;
use std::io;
use std::io::BufRead;

use icepick::screen::Screen;

#[allow(dead_code)]
fn main() {
    let initial_query = extract_initial_query();
    let lines = read_lines(io::stdin().lock());
    let mut screen = Screen::new();

    let result = screen.run_search(lines, initial_query);
    screen.move_cursor_to_end();
    screen.reset();
    println!("{}", result.unwrap_or_default());
}

fn extract_initial_query() -> Option<String> {
    let args: Vec<String> = get_args();
    let mut opts = Options::new();
    opts.optopt("s", "search", "initial search query", "");

    let matches = match opts.parse(&args[1..]) {
        Ok(m) => m,
        Err(f) => {
            panic!("{}", f)
        }
    };

    matches.opt_str("s")
}

fn get_args() -> Vec<String> {
    std::env::args().collect()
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
