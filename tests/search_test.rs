extern crate icepick;

#[cfg(test)]
mod tests {
    pub use icepick::search::Search;

    pub fn input_times(n: usize) ->Vec<String> {
        let choices = ["choice".to_string()];
        let mut result: Vec<String> = Vec::new();
        for choice in choices.iter().cycle().take(n) {
            result.push(choice.clone());
        }
        result
    }

    #[test]
    fn it_selects_the_first_choice_by_default() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.selection(), Some("one".to_string()));
    }

    #[test]
    fn it_selets_the_second_when_down_is_called() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.down().selection(), Some("two".to_string()));
    }

    #[test]
    fn it_loop_around_when_reaching_end_of_list() {
        let choices = vec!["one".to_string(),
                           "two".to_string(),
                           "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.down().down().down().down().selection(), Some("two".to_string()));
    }

    #[test]
    fn it_loop_around_when_reaching_top_of_list() {
        let choices = vec!["one".to_string(),
                           "two".to_string(),
                           "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.up().up().selection(), Some("two".to_string()));
    }

    #[test]
    fn it_loop_around_when_reaching_visible_limit() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.down().down().down().down().selection(), Some("two".to_string()));
    }

    #[test]
    fn it_moves_down_the_filtered_search_results() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.append_to_search("t").down().selection(), Some("three".to_string()));
    }

    #[test]
    fn it_moves_down_the_filtered_search_results_twice() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.append_to_search("t").append_to_search("w").selection(), Some("two".to_string()));
    }

    #[test]
    fn it_handles_not_matching_anything() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.append_to_search("x").selection(), None);
    }

    #[test]
    fn up_match_nothing_after_filtering_all_out() {
        let choices = vec!["one".to_string(), 
                           "two".to_string(), 
                           "three".to_string()];

        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.append_to_search("x").up().selection(), None);
    }

    #[test]
    fn down_match_nothing_after_filtering_all_out() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.append_to_search("x").down().selection(), None);
    }

    #[test]
    fn backspaces_over_characters() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let initial = Search::blank(&choices, None, 20);

        let search = initial.append_to_search("e");

        assert_eq!(search.query, "e");
        assert_eq!(search.backspace().query, "");
    }

    #[test]
    fn resets_the_index_when_removing_char_from_search() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.append_to_search("e").down().backspace().current, 0);
    }

    #[test]
    fn resets_the_index_when_adding_char_to_seach() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.down().append_to_search("o").current, 0);
    }

    #[test]
    fn previous_results_appear_after_backspace() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.append_to_search("t").backspace().num_matches(), 3);
    }

    #[test]
    fn initial_search_is_not_done() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert!(!search.is_done());
    }

    #[test]
    fn backspace_over_initial_doesnt_crash() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        search.backspace();
    }

    #[test]
    fn done_search_is_done() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert!(search.done().is_done());
    }

    #[test]
    fn done_search_has_selection() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.done().selection(), Some("one".to_string()));
    }

    #[test]
    fn loop_around_when_reaching_bottom_of_choices() {
        let choices = vec!["one".to_string(), "two".to_string(), "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.append_to_search("n").down().selection(), Some("one".to_string()));
    }

    #[test]
    fn loop_around_when_reaching_top_of_choices() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.append_to_search("n").up().selection(), Some("one".to_string()));
    }

    #[test]
    fn search_is_case_insensitive() {
        let choices = vec!["one".to_string(),
        "two".to_string(),
        "three".to_string()];
        let search = Search::blank(&choices, None, 20);

        assert_eq!(search.append_to_search("T").num_matches(), 2);
    }

    #[test]
    fn keeps_all_matches_beyond_the_visible_limit() {
        let many_choices = input_times(30);
        let search = Search::blank(&many_choices, None, 20);
        assert_eq!(search.result.len(), 30);
        assert_eq!(search.append_to_search("c").result.len(), 30);
    }

    #[test]
    fn selection_goes_through_all_results() {
        let choices = vec!["one".to_string(), "two".to_string(), "three".to_string()];

        let up = Search::blank(&choices, None, 2).up();
        assert_eq!(up.selection(), Some("three".to_string()));

        let down = Search::blank(&choices, None, 2).down().down();
        assert_eq!(down.selection(), Some("three".to_string()));
        assert_eq!(down.down().selection(), Some("one".to_string()));
    }

    #[test]
    fn scrolls_only_to_keep_the_selection_visible() {
        let choices = input_times(5);
        let mut search = Search::blank(&choices, None, 3);

        // (current, first_visible) after each step, wrapping around at both ends
        for expected in [(1, 0), (2, 0), (3, 1), (4, 2), (0, 0)] {
            search = search.down();
            assert_eq!((search.current, search.first_visible), expected);
        }
        for expected in [(4, 2), (3, 2), (2, 2), (1, 1), (0, 0)] {
            search = search.up();
            assert_eq!((search.current, search.first_visible), expected);
        }

        let search = search.up();
        assert_eq!(search.append_to_search("c").first_visible, 0);
    }

    #[test]
    fn initial_search_filters_the_choices() {
        let choices = vec!["one".to_string(), "two".to_string(), "three".to_string()];
        let search = Search::blank(&choices, Some("tw".to_string()), 20);

        assert_eq!(search.query, "tw");
        assert_eq!(search.selection(), Some("two".to_string()));
        assert_eq!(search.backspace().num_matches(), 2);
    }

    #[test]
    fn a_worse_match_does_not_replace_a_better_one() {
        let choices = vec!["a".to_string(), "ab".to_string(), "abc".to_string()];
        let search = Search::blank(&choices, None, 2).append_to_search("a");

        assert_eq!(search.down().selection(), Some("ab".to_string()));
    }

    #[test]
    fn equally_good_results_keep_their_order() {
        let choices: Vec<String> = (10..40).map(|n| n.to_string()).collect();
        let first_five = |search: &Search| -> Vec<String> {
            search.result.iter().take(5).map(|result| result.original.clone()).collect()
        };

        let search = Search::blank(&choices, None, 5).append_to_search("2").backspace();
        assert_eq!(first_five(&search), ["10", "11", "12", "13", "14"]);

        let search = search.append_to_search("2");
        assert_eq!(first_five(&search), ["12", "20", "21", "22", "23"]);
    }

    #[test]
    fn pages_through_the_list_and_stops_at_the_ends() {
        let choices = input_times(10);
        let mut search = Search::blank(&choices, None, 4).down();

        // (current, first_visible) after each step
        for expected in [(5, 4), (9, 6), (9, 6)] {
            search = search.page_down();
            assert_eq!((search.current, search.first_visible), expected);
        }
        for expected in [(5, 2), (1, 0), (0, 0), (0, 0)] {
            search = search.page_up();
            assert_eq!((search.current, search.first_visible), expected);
        }
    }

    #[test]
    fn paging_works_in_short_and_empty_lists() {
        let choices = input_times(3);
        let search = Search::blank(&choices, None, 20).page_down();
        assert_eq!((search.current, search.first_visible), (2, 0));
        let search = search.page_up();
        assert_eq!((search.current, search.first_visible), (0, 0));

        let search = search.append_to_search("x").page_down().page_up();
        assert_eq!((search.current, search.selection()), (0, None));
    }
}
