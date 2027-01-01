use crate::ansi::Ansi;
use crate::score::Match;
use crate::theme::Theme;

#[derive(PartialEq, Debug)]
pub enum Text<'a> {
    Topline(String),
    Colored(Match<'a>),
    Highlight(String),
    Blank,
}

pub trait Printable {
    fn print(self, ansi: &mut Ansi, theme: &Theme);
}

impl<'a> Printable for Text<'a> {
    fn print(self, ansi: &mut Ansi, theme: &Theme) {
        // Cut the text before adding colors, so the color codes stay whole and take no space.
        let width = ansi.io.dimensions().0;
        let line = match self {
            Text::Topline(text) => theme.topline.paint(&trim(&text, width)),
            Text::Colored(matching) => {
                let (start, middle, end) = matching.parts();
                let start = trim(&start, width);
                let width = width - start.chars().count();
                let middle = trim(&middle, width);
                let end = trim(&end, width - middle.chars().count());
                format!(
                    "{}{}{}",
                    theme.text.paint(&start),
                    theme.matched.paint(&middle),
                    theme.text.paint(&end)
                )
            }
            Text::Highlight(text) => theme.selected.paint(&trim(&text, width)),
            Text::Blank => String::new(),
        };
        ansi.print(&line);
    }
}

// shortcut: counts characters, not columns; use unicode-width if double-width text must fit exactly.
fn trim(line: &str, width: usize) -> String {
    line.chars().take(width).collect()
}
