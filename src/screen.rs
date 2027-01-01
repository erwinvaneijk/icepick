use crate::ansi::Ansi;
use crate::fake_tty::FakeIO;
use crate::renderer::Renderer;
use crate::search::Search;
use crate::text::Printable;
use crate::text::Text;
use crate::theme::Theme;
use crate::tty::TTY;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use keybinds::Keybinds;
use std::io::{ErrorKind, Result};
use std::ptr;

type Action = fn(Search) -> Search;

pub struct Screen<'a> {
    pub ansi: Ansi<'a>,
    pub height: usize,
    pub width: usize,
    pub theme: Theme,
    keybinds: Keybinds<Action>,
}

fn default_keybinds() -> Keybinds<Action> {
    let binds: [(&str, Action); 12] = [
        ("Up", |search| search.up()),
        ("Ctrl+p", |search| search.up()),
        ("Down", |search| search.down()),
        ("Ctrl+n", |search| search.down()),
        ("PageUp", |search| search.page_up()),
        ("Ctrl+b", |search| search.page_up()),
        ("PageDown", |search| search.page_down()),
        ("Ctrl+f", |search| search.page_down()),
        ("Backspace", |search| search.backspace()),
        ("Enter", |search| search.done()),
        // Enter, if it was pressed before the terminal was set up.
        ("Ctrl+j", |search| search.done()),
        ("Ctrl+c", |search| search.cancel()),
    ];
    let mut keybinds = Keybinds::default();
    for (key, action) in binds {
        keybinds.bind(key, action).expect("the keys above are valid");
    }
    keybinds
}

impl<'a> Screen<'a> {
    pub fn new() -> Result<Screen<'a>> {
        let ansi = Ansi {
            io: Box::new(TTY::new()?),
        };
        let (width, height) = ansi.io.dimensions();
        Ok(Screen {
            ansi,
            height,
            width: width - 1,
            theme: Theme::default(),
            keybinds: default_keybinds(),
        })
    }

    pub fn fake() -> Screen<'a> {
        Screen::fake_with_input(vec![])
    }

    pub fn fake_with_input(input: Vec<KeyEvent>) -> Screen<'a> {
        Screen {
            ansi: Ansi {
                io: Box::new(FakeIO::new_with_input(input)),
            },
            height: 20,
            width: 10,
            theme: Theme::default(),
            keybinds: default_keybinds(),
        }
    }

    pub fn handle_keystroke<'s>(&mut self, search: Search<'s>, key: KeyEvent) -> Search<'s> {
        if let Some(action) = self.keybinds.dispatch(key) {
            return action(search);
        }
        match key.code {
            // Capitals come with Shift.
            KeyCode::Char(character) if (key.modifiers - KeyModifiers::SHIFT).is_empty() => {
                search.append_to_search(&character.to_string())
            }
            // Other special keys do nothing.
            _ => search,
        }
    }

    pub fn print(&mut self, search: &Search) {
        let renderer = Renderer;
        let result = renderer.render(search);
        self.ansi.hide_cursor();

        let start_line = self.height.saturating_sub(search.visible_limit + 1);

        for (idx, text) in result.into_iter().enumerate() {
            self.write(start_line + idx, text);
        }
        self.ansi
            .set_position(start_line, renderer.header(search).chars().count());
        self.ansi.show_cursor();
    }

    pub fn write(&mut self, line: usize, text: Text) {
        self.ansi.blank_line(line);
        self.ansi.set_position(line, 0);

        text.print(&mut self.ansi, &self.theme);
    }

    pub fn clear(&mut self, lines: usize) {
        for _ in 0..lines {
            self.ansi.print("\n");
        }
    }

    pub fn reset(&mut self) {
        self.ansi.io.reset();
    }

    pub fn move_cursor_to_end(&mut self) {
        // Cleared, so nothing is left behind the printed selection.
        self.ansi.blank_line(self.height - 1);
    }

    /// Returns the index of the selected line, or an error if the user cancelled the search.
    pub fn run_search(
        &mut self,
        lines: &[String],
        initial_query: Option<String>,
    ) -> Result<Option<usize>> {
        // One row is for the query.
        let visible_limit = self.height.saturating_sub(1).clamp(1, 20);
        let mut search = Search::blank(lines, initial_query, visible_limit);

        self.clear(visible_limit);

        while !search.is_done() {
            self.print(&search);
            let input = self.ansi.io.read();

            match input {
                Some(key) => search = self.handle_keystroke(search, key),
                None => break,
            };
        }

        if search.is_cancelled() {
            return Err(ErrorKind::Interrupted.into());
        }
        // Compare addresses, because different lines can have the same text.
        Ok(search
            .result
            .get(search.current)
            .and_then(|selected| lines.iter().position(|line| ptr::eq(line, selected.original))))
    }
}
