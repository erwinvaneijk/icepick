#[cfg(test)]
mod tests {
    use std::process::{Command, Output, Stdio};

    fn icepick(option: &str) -> Output {
        Command::new(env!("CARGO_BIN_EXE_icepick"))
            .arg(option)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    #[test]
    fn unknown_option_gives_an_error_message() {
        let output = icepick("--unknown");
        let message = String::from_utf8(output.stderr).unwrap();

        assert_eq!(output.status.code(), Some(2));
        assert!(message.starts_with("error: unexpected argument '--unknown'"), "{}", message);
        assert!(output.stdout.is_empty());
    }

    #[test]
    fn help_describes_the_options() {
        let output = icepick("--help");
        let help = String::from_utf8(output.stdout).unwrap();

        assert!(output.status.success());
        assert!(help.contains("--search <QUERY>"), "{}", help);
    }
}
