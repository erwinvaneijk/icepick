extern crate icepick;

#[cfg(test)]
mod tests {
    use icepick::ansi::Ansi;
    use icepick::fake_tty::FakeIO;
    use icepick::score::{Match, Quality};
    use icepick::text::{Printable, Text};
    use icepick::theme::Theme;

    pub fn assert_results_in<F: FnMut(&mut Ansi)>(expected: &str, mut f: F) {
        let mut ansi = Ansi {
            io: Box::new(FakeIO::new()),
        };

        f(&mut ansi);
        let inner_box = ansi.io;
        assert_eq!(inner_box.last(), expected);
    }

    #[test]
    fn escapes_a_str() {
        assert_results_in("\x1b[something", |ansi| ansi.escape("something"));
    }

    #[test]
    fn clears_the_screen() {
        assert_results_in("\x1b[2J", |ansi| ansi.clear());
    }

    #[test]
    fn hides_the_cursor() {
        assert_results_in("\x1b[?25l", |ansi| ansi.hide_cursor());
    }

    #[test]
    fn shows_the_cursor() {
        assert_results_in("\x1b[?25h", |ansi| ansi.show_cursor());
    }

    #[test]
    fn sets_the_position() {
        assert_results_in("\x1b[9;13H", |ansi| {
            ansi.set_position(8, 12);
        });
    }

    #[test]
    fn prints_the_selected_line_inverted() {
        assert_results_in("\x1b[7mtest\x1b[0m", |ansi| {
            Text::Highlight("test".to_string()).print(ansi, &Theme::default());
        });
    }

    #[test]
    fn prints_the_matched_part_in_blue() {
        let choice = "one".to_string();
        let matching = Match::new(Quality(1.0), 1..2, &choice);
        assert_results_in("o\x1b[34mn\x1b[0me", |ansi| {
            Text::Colored(matching.clone()).print(ansi, &Theme::default());
        });
    }

    #[test]
    fn cuts_long_lines_without_cutting_the_colors() {
        // The fake terminal is 50 characters wide.
        let choice = "é".repeat(60);
        let matching = Match::new(Quality(1.0), 96..104, &choice);
        let expected = format!("{}\x1b[34méé\x1b[0m", "é".repeat(48));
        assert_results_in(&expected, |ansi| {
            Text::Colored(matching.clone()).print(ansi, &Theme::default());
        });
    }
}
