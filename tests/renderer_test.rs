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
}
