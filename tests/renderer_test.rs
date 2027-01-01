extern crate icepick;

#[cfg(test)]
mod tests {
    pub use icepick::search::Search;
    pub use icepick::text::Text;
    pub use icepick::renderer::Renderer;
    pub use icepick::score::Match;

    #[test]
    fn renders_selected_matches_with_a_highlight() {
        let choices = vec!["one".to_string(),
        "one".to_string(),
        "one".to_string()];

        let renderer = Renderer;

        let search = Search::blank(&choices, None, 2).down();
        let output = renderer.render(&search);
        let text = &choices[1];

        assert_eq!(vec![Text::Topline("3 > ".to_string()),
        Text::Colored(Match::with_empty_range(text)),
        Text::Highlight("one".to_string())], output);

    }

    #[test]
    fn renders_a_mismatch() {
        let choices = vec!["one".to_string(),
        "one".to_string(),
        "one".to_string()];

        let renderer = Renderer;

        let search = Search::blank(&choices, None, 2).append_to_search("z");
        let output = renderer.render(&search);

        assert_eq!(vec![Text::Topline("0 > z".to_string()),
        Text::Blank,
        Text::Blank], output);
    }

    #[test]
    fn renders_the_part_of_the_list_around_the_selection() {
        let choices = vec!["one".to_string(), "two".to_string(), "three".to_string(), "four".to_string()];

        let search = Search::blank(&choices, None, 2).down().down();
        let output = Renderer.render(&search);

        assert_eq!(vec![Text::Topline("4 > ".to_string()),
        Text::Colored(Match::with_empty_range(&choices[1])),
        Text::Highlight("three".to_string())], output);
    }
}
