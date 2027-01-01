use crate::search::Search;
use crate::text::Text;

pub struct Renderer;

impl Renderer {
    pub fn render<'a>(&'a self, search: &'a Search) -> Vec<Text<'a>> {
        let mut result = Vec::new();
        result.push(Text::Topline(self.header(search)));

        for position in 0..search.visible_limit {
            let index = search.first_visible + position;
            let element = match search.result.get(index) {
                Some(choice) if index == search.current => Text::Highlight(choice.original.clone()),
                Some(choice) => Text::Colored(choice.clone()),
                None => Text::Blank
            };
            result.push(element);
        }
        result
    }

    pub fn header(&self, search: &Search) -> String {
        format!("{} > {}", search.num_matches(), search.query)
    }
}
