extern crate crossterm;
extern crate icepick;

#[cfg(test)]
mod tests {
    pub use icepick::search::Search;
    pub use icepick::screen::Screen;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

    fn key(character: char) -> KeyEvent {
        KeyCode::Char(character).into()
    }

    fn ctrl(character: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(character), KeyModifiers::CONTROL)
    }

    #[test]
    fn moves_the_selection_down_for_ctrl_n() {
        let choices = vec!["one".to_string(), "two".to_string()];
        let mut screen = Screen::fake();

        let search = Search::blank(&choices, None, 10);
        let result = screen.handle_keystroke(search, ctrl('n'));
        assert_eq!(result.selection(), Some("two".to_string()));
    }

    #[test]
    fn moves_the_selection_up_for_ctrl_p() {
        let choices = vec!["one".to_string(), "two".to_string()];
        let mut screen = Screen::fake();

        let search = Search::blank(&choices, None, 10).down();
        let result = screen.handle_keystroke(search, ctrl('p'));
        assert_eq!(result.selection(), Some("one".to_string()));
    }

    #[test]
    fn moves_the_selection_with_the_cursor_keys() {
        let choices = vec!["one".to_string(), "two".to_string(), "three".to_string()];
        let mut screen = Screen::fake();

        let search = Search::blank(&choices, None, 10);
        let search = screen.handle_keystroke(search, KeyCode::Down.into());
        let search = screen.handle_keystroke(search, KeyCode::Down.into());
        assert_eq!(search.selection(), Some("three".to_string()));
        let search = screen.handle_keystroke(search, KeyCode::Up.into());
        assert_eq!(search.selection(), Some("two".to_string()));
    }

    #[test]
    fn capitals_are_added_to_the_search() {
        let choices = vec!["one".to_string()];
        let capital = KeyEvent::new(KeyCode::Char('O'), KeyModifiers::SHIFT);
        let search = Screen::fake().handle_keystroke(Search::blank(&choices, None, 10), capital);
        assert_eq!(search.query, "O");
    }

    #[test]
    fn changing_the_search_selects_the_first_result() {
        let choices = vec!["one".to_string(), "two".to_string(), "three".to_string()];
        let mut screen = Screen::fake();

        let search = screen.handle_keystroke(Search::blank(&choices, None, 10), KeyCode::Down.into());
        let search = screen.handle_keystroke(search, key('t'));
        assert_eq!(search.current, 0);

        let search = screen.handle_keystroke(search, KeyCode::Down.into());
        let search = screen.handle_keystroke(search, KeyCode::Backspace.into());
        assert_eq!(search.current, 0);
    }

    #[test]
    fn other_special_keys_do_nothing() {
        let choices = vec!["one".to_string(), "two".to_string()];
        let mut screen = Screen::fake();

        let alt_x = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::ALT);
        for key in [KeyCode::Esc.into(), KeyCode::Left.into(), KeyCode::Delete.into(), alt_x, ctrl('a')] {
            let search = screen.handle_keystroke(Search::blank(&choices, None, 10).down(), key);
            assert_eq!((search.query.as_str(), search.current), ("", 1));
        }
    }

    #[test]
    fn removes_the_last_character_for_delete() {
        let choices = vec!["one".to_string(), "two".to_string()];
        let mut screen = Screen::fake();

        let search = Search::blank(&choices, None, 10).append_to_search("w").append_to_search("x");
        let result = screen.handle_keystroke(search, KeyCode::Backspace.into());
        assert_eq!(result.selection(), Some("two".to_string()));
    }

    #[test]
    fn marks_a_search_as_done_for_enter() {
        let choices = vec!["one".to_string(), "two".to_string()];
        let mut screen = Screen::fake();

        let search = Search::blank(&choices, None, 10);
        let result = screen.handle_keystroke(search, KeyCode::Enter.into());
        assert!(result.is_done());
    }

    #[test]
    fn blanks_amount_of_lines() {
        let mut screen = Screen::fake();

        screen.clear(4);
        let lines = screen.ansi.io.lines();
        let expected_lines = vec!["\n", "\n", "\n", "\n"];

        assert_eq!(lines, expected_lines);
    }

    #[test]
    fn test_run_search_and_look_for_t() {
        let choices = vec!["one".to_string(), "two".to_string()];
        let mut screen = Screen::fake_with_input(vec![key('t')]);

        let result = screen.run_search(&choices, None).unwrap();
        assert_eq!(result, Some(1))
    }

    #[test]
    fn run_search_immediatly_done() {
        let choices = vec!["one".to_string(), "two".to_string()];
        let mut screen = Screen::fake_with_input(vec![KeyCode::Enter.into()]);
        let result = screen.run_search(&choices, None).unwrap();
        assert_eq!(result, Some(0))
    }

    #[test]
    fn every_result_gets_its_own_row_on_the_screen() {
        let choices: Vec<String> = (0..30).map(|n| n.to_string()).collect();
        let mut screen = Screen::fake_with_input(vec![KeyCode::Enter.into()]);
        screen.run_search(&choices, None).unwrap();

        let lines = screen.ansi.io.lines();
        // The fake screen has 20 rows: the query and 19 results.
        for (row, text) in [(1, "30 > "), (2, "\x1b[7m0\x1b[0m"), (20, "\x1b[34m\x1b[0m18")] {
            let written = lines.iter().position(|line| line == text).unwrap();
            assert_eq!(lines[written - 1], format!("\x1b[{};1H", row));
        }
        assert!(!lines.contains(&"\x1b[21;1H".to_string()));
    }

    #[test]
    fn run_search_tells_lines_with_the_same_text_apart() {
        let choices = vec!["other".to_string(), "same".to_string(), "same".to_string()];

        // The fake input is read from the end.
        let mut screen = Screen::fake_with_input(vec![KeyCode::Enter.into(), key('s')]);
        let first = screen.run_search(&choices, None).unwrap();
        let mut screen = Screen::fake_with_input(vec![KeyCode::Enter.into(), ctrl('n'), key('s')]);
        let second = screen.run_search(&choices, None).unwrap();

        let mut selected = [first, second];
        selected.sort();
        assert_eq!(selected, [Some(1), Some(2)]);
    }

    #[test]
    fn run_search_without_a_match_selects_nothing() {
        let choices = vec!["one".to_string()];
        let mut screen = Screen::fake_with_input(vec![KeyCode::Enter.into(), key('x')]);
        assert_eq!(screen.run_search(&choices, None).unwrap(), None);
    }

    #[test]
    fn pages_with_the_page_keys_and_their_aliases() {
        let choices: Vec<String> = (0..10).map(|n| n.to_string()).collect();
        let mut screen = Screen::fake();

        for (up, down) in [(KeyCode::PageUp.into(), KeyCode::PageDown.into()), (ctrl('b'), ctrl('f'))] {
            let search = Search::blank(&choices, None, 4);
            let search = screen.handle_keystroke(search, down);
            let search = screen.handle_keystroke(search, down);
            assert_eq!(search.selection(), Some("8".to_string()));
            let search = screen.handle_keystroke(search, up);
            assert_eq!(search.selection(), Some("4".to_string()));
        }
    }

    #[test]
    fn ctrl_c_cancels_the_search() {
        let choices = vec!["one".to_string()];
        let mut screen = Screen::fake_with_input(vec![ctrl('c')]);
        assert!(screen.run_search(&choices, None).is_err());
    }
}
