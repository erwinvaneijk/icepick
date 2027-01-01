use crate::ansi::Ansi;
use crate::score::Match;

#[derive(PartialEq, Debug)]
pub enum Text<'a> {
    Colored(Match<'a>),
    Normal(String),
    Highlight(String),
    Blank,
}

pub trait Printable {
    fn print(self, ansi: &mut Ansi);
}

impl<'a> Printable for Text<'a> {
    fn print(self, ansi: &mut Ansi) {
        match self {
            Text::Colored(ref matching) => {
                let (start, middle, end) = matching.parts();
                let text = format!("{}{}{}{}{}", start, Ansi::esc("34m"), middle, Ansi::esc("0m"), end);
                ansi.print(&text);
            }
            Text::Normal(ref text) => {
                ansi.print(text);
            }
            Text::Highlight(ref text) => {
                ansi.inverted(text);
            }
            Text::Blank => ansi.print(""),
        };
    }
}
