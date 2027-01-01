extern crate icepick;

#[cfg(test)]
mod tests {
    use icepick::theme::Theme;

    #[test]
    fn uses_named_hex_and_terminal_colors() {
        let theme = Theme::parse(
            "colors: {sky: '66d9ef'}\n\
             topline: {foreground: sky, background: '#010203'}\n\
             matched: {foreground: red, font-style: bold underline}\n\
             selected: {}",
        )
        .unwrap();

        assert_eq!(theme.topline.paint("x"), "\x1b[38;2;102;217;239;48;2;1;2;3mx\x1b[0m");
        assert_eq!(theme.matched.paint("x"), "\x1b[31;1;4mx\x1b[0m");
        assert_eq!(theme.selected.paint("x"), "x");
    }

    #[test]
    fn omitted_items_keep_the_default_style() {
        assert_eq!(Theme::parse("").unwrap(), Theme::default());

        let theme = Theme::parse("topline: {foreground: red}").unwrap();
        assert_eq!(theme.matched, Theme::default().matched);
        assert_eq!(theme.selected, Theme::default().selected);
    }

    #[test]
    fn mistakes_name_the_item_and_the_problem() {
        for (source, expected) in [
            ("macthed: {}", "unknown item 'macthed'"),
            ("matched: {color: red}", "matched: unknown property 'color'"),
            ("matched: {foreground: sky}", "matched: unknown color 'sky'"),
            ("matched: {foreground: +12345}", "matched: expected text; put quotes around colors, such as '001100'"),
            ("matched: {foreground: '+12345'}", "matched: unknown color '+12345'"),
            ("matched: {foreground: 'ééé'}", "matched: unknown color 'ééé'"),
            ("matched: {font-style: big}", "matched: unknown font-style 'big'"),
            ("colors: {sky: 001100}\nmatched: {foreground: sky}", "matched: expected text; put quotes around colors, such as '001100'"),
            ("matched: red", "matched: expected 'name: value' entries"),
            ("colors: red", "colors: expected 'name: value' entries"),
        ] {
            assert_eq!(Theme::parse(source), Err(expected.to_string()), "{}", source);
        }
        assert!(Theme::parse("matched: {").is_err());
    }

    #[test]
    fn the_example_theme_styles_every_item() {
        let theme = Theme::parse(include_str!("../themes/molokai.yml")).unwrap();
        let default = Theme::default();

        assert_ne!(theme.topline, default.topline);
        assert_ne!(theme.text, default.text);
        assert_ne!(theme.matched, default.matched);
        assert_ne!(theme.selected, default.selected);
    }
}
