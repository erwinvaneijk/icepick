use crate::ansi::Ansi;
use crate::fake_tty::FakeIO;
use crate::renderer::Renderer;
use crate::search::Search;
use crate::text::Printable;
use crate::text::Text;
use crate::theme::Theme;
use crate::tty::TTY;
use std::io::Result;
use std::ptr;

pub struct Screen<'a> {
    pub ansi: Ansi<'a>,
    pub height: usize,
    pub width: usize,
    pub theme: Theme,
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
        })
    }

    pub fn fake() -> Screen<'a> {
        Screen::fake_with_input(vec![])
    }

    pub fn fake_with_input(input: Vec<&str>) -> Screen<'a> {
        Screen {
            ansi: Ansi {
                io: Box::new(FakeIO::new_with_input(input)),
            },
            height: 20,
            width: 10,
            theme: Theme::default(),
        }
    }

    pub fn handle_keystroke(&self, search: Search<'a>, input: &str) -> Search<'a> {
        match input {
            "\u{e}" | "\u{1b}[B" | "\u{1b}OB" => search.down(),
            "\u{10}" | "\u{1b}[A" | "\u{1b}OA" => search.up(),
            "\u{7f}" => search.backspace(),
            "\n" => search.done(),
            "\u{6}" | "\u{1b}[6~" => search.page_down(),
            "\u{2}" | "\u{1b}[5~" => search.page_up(),
            // Escape and other special keys do nothing.
            _ if input.starts_with('\u{1b}') => search,
            _ => search.append_to_search(input),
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

    /// Returns the index of the selected line.
    pub fn run_search(
        &mut self,
        lines: &[String],
        initial_query: Option<String>,
    ) -> Option<usize> {
        // One row is for the query.
        let visible_limit = self.height.saturating_sub(1).clamp(1, 20);
        let mut search = Search::blank(lines, initial_query, visible_limit);

        self.clear(visible_limit);

        while !search.is_done() {
            self.print(&search);
            let input = self.ansi.io.read();

            match input {
                Some(character) => {
                    search = self.handle_keystroke(search, character.as_ref());
                }
                None => break,
            };
        }

        // Compare addresses, because different lines can have the same text.
        let selected = search.result.get(search.current)?;
        lines.iter().position(|line| ptr::eq(line, selected.original))
    }
}
