use crate::score;
use crate::score::Match;

#[derive(Debug)]
pub struct Search<'s> {
    pub query: String,
    pub current: usize,
    pub result: Vec<Match<'s>>,
    choice_stack: ChoiceStack<'s>,
    pub visible_limit: usize,
    /// Index of the result on the first row of the screen.
    pub first_visible: usize,
    done: bool,
    cancelled: bool,
}

#[derive(Debug)]
struct ChoiceStack<'s> {
    content: Vec<Vec<&'s String>>,
}

impl<'s> ChoiceStack<'s> {
    pub fn new(input: &'s [String]) -> ChoiceStack<'s> {
        let initial_choices = input.iter().collect();

        ChoiceStack {
            content: vec![initial_choices],
        }
    }

    pub fn push(&mut self, frame: Vec<&'s String>) {
        self.content.push(frame);
    }

    pub fn pop(&mut self) {
        if self.content.len() > 1 {
            self.content.pop();
        }
    }

    pub fn peek(&self) -> &Vec<&'s String> {
        self.content.last().unwrap()
    }

    pub fn last_size(&self) -> usize {
        self.peek().len()
    }
}

impl<'s> Search<'s> {
    pub fn blank(
        choices: &'s [String],
        initial_search: Option<String>,
        visible_limit: usize,
    ) -> Search<'s> {
        let choice_stack = ChoiceStack::new(choices);

        let result = choices
            .iter()
            .map(Match::with_empty_range)
            .collect();

        let search = Search::new(String::new(), choice_stack, result, visible_limit, false);

        // One character at a time, so backspace can step back through the initial query.
        initial_search
            .unwrap_or_default()
            .chars()
            .fold(search, |search, c| search.append_to_search(&c.to_string()))
    }

    fn new(
        query: String,
        choice_stack: ChoiceStack<'s>,
        result: Vec<Match<'s>>,
        visible_limit: usize,
        done: bool,
    ) -> Search<'s> {
        Search {
            current: 0,
            query,
            result,
            choice_stack,
            visible_limit,
            first_visible: 0,
            done,
            cancelled: false,
        }
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn done(mut self) -> Search<'s> {
        self.done = true;
        self
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled
    }

    /// Ends the search without a selection.
    pub fn cancel(mut self) -> Search<'s> {
        self.cancelled = true;
        self.done()
    }

    pub fn selection(&self) -> Option<String> {
        self.result.get(self.current).map(|t| t.original.clone())
    }

    fn new_for_index(mut self, index: usize) -> Search<'s> {
        self.current = index;
        // Scroll only as far as needed to keep the selection on the screen.
        self.first_visible = self
            .first_visible
            .max((index + 1).saturating_sub(self.visible_limit))
            .min(index);
        self
    }

    /// Best matches first. Equally good ones stay in their original order.
    fn sorted(mut matches: Vec<Match<'s>>) -> Vec<Match<'s>> {
        matches.sort_by(|a, b| b.quality.to_f32().total_cmp(&a.quality.to_f32()));
        matches
    }

    pub fn iter_matches<F: FnMut(Match<'s>)>(query: &str, choices: &[&'s String], mut f: F) {
        let lower_query = query.to_ascii_lowercase();

        for choice in choices.iter() {
            match score::score(choice, &lower_query) {
                None => continue,
                Some(m) => f(m),
            };
        }
    }

    pub fn down(self) -> Search<'s> {
        let next_index = self.next_index();
        self.new_for_index(next_index)
    }

    pub fn up(self) -> Search<'s> {
        let next_index = self.prev_index();
        self.new_for_index(next_index)
    }

    /// Moves a whole screen, and stops at the end instead of wrapping around.
    pub fn page_down(mut self) -> Search<'s> {
        let next_index = (self.current + self.visible_limit).min(self.result.len().saturating_sub(1));
        self.first_visible = (self.first_visible + self.visible_limit)
            .min(self.result.len().saturating_sub(self.visible_limit));
        self.new_for_index(next_index)
    }

    pub fn page_up(mut self) -> Search<'s> {
        let next_index = self.current.saturating_sub(self.visible_limit);
        self.first_visible = self.first_visible.saturating_sub(self.visible_limit);
        self.new_for_index(next_index)
    }

    pub fn append_to_search(mut self, input: &str) -> Search<'s> {
        let mut new_query = self.query.clone();
        new_query.push_str(input.as_ref());

        let mut result = Vec::new();
        Search::iter_matches(new_query.as_ref(), self.choice_stack.peek(), |matching| {
            result.push(matching)
        });

        self.choice_stack.push(result.iter().map(|matching| matching.original).collect());

        Search::new(
            new_query,
            self.choice_stack,
            Search::sorted(result),
            self.visible_limit,
            self.done,
        )
    }

    pub fn backspace(mut self) -> Search<'s> {
        let mut new_query = self.query.clone();
        new_query.pop();

        self.choice_stack.pop();

        let mut result = Vec::new();
        Search::iter_matches(new_query.as_ref(), self.choice_stack.peek(), |matching| {
            result.push(matching)
        });

        Search::new(
            new_query,
            self.choice_stack,
            Search::sorted(result),
            self.visible_limit,
            self.done,
        )
    }

    fn next_index(&self) -> usize {
        if self.current + 1 >= self.result.len() {
            0
        } else {
            self.current + 1
        }
    }

    fn prev_index(&self) -> usize {
        if self.result.is_empty() {
            0
        } else if self.current == 0 {
            self.result.len() - 1
        } else {
            self.current - 1
        }
    }

    pub fn num_matches(&self) -> usize {
        self.choice_stack.last_size()
    }
}
