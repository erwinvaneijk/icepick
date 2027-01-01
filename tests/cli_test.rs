extern crate libc;

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Output, Stdio};

    fn icepick(options: &[&str]) -> Output {
        icepick_with_config("/nonexistent", options)
    }

    fn icepick_with_config(directory: &str, options: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_icepick"));
        // A new session has no terminal, also when the tests are started from one.
        unsafe {
            command.pre_exec(|| {
                libc::setsid();
                Ok(())
            });
        }
        command
            .args(options)
            .env("XDG_CONFIG_HOME", directory)
            .stdin(Stdio::null())
            .output()
            .unwrap()
    }

    #[test]
    fn unknown_option_gives_an_error_message() {
        let output = icepick(&["--unknown"]);
        let message = String::from_utf8(output.stderr).unwrap();

        assert_eq!(output.status.code(), Some(2));
        assert!(message.starts_with("error: unexpected argument '--unknown'"), "{}", message);
        assert!(output.stdout.is_empty());
    }

    #[test]
    fn help_describes_the_options() {
        let output = icepick(&["--help"]);
        let help = String::from_utf8(output.stdout).unwrap();

        assert!(output.status.success());
        assert!(help.contains("--search <QUERY>"), "{}", help);
    }

    #[test]
    fn missing_theme_gives_an_error_message() {
        let output = icepick(&["--theme", "missing"]);
        let message = String::from_utf8(output.stderr).unwrap();

        assert_eq!(output.status.code(), Some(2));
        assert!(message.contains("/nonexistent/icepick/themes/missing.yml: No such file"), "{}", message);
    }

    #[test]
    fn missing_terminal_gives_an_error_message() {
        let output = icepick(&[]);
        let message = String::from_utf8(output.stderr).unwrap();

        assert_eq!(output.status.code(), Some(1));
        assert!(message.starts_with("error: cannot open the terminal: "), "{}", message);
    }

    fn error_with_config(name: &str, config: &str, options: &[&str]) -> String {
        let home = format!("{}/{}", env!("CARGO_TARGET_TMPDIR"), name);
        let directory = format!("{}/icepick", home);
        fs::create_dir_all(format!("{}/themes", directory)).unwrap();
        fs::write(format!("{}/config.yml", directory), config).unwrap();
        fs::write(format!("{}/themes/mine.yml", directory), "matched: {foreground: red}").unwrap();
        String::from_utf8(icepick_with_config(&home, options).stderr).unwrap()
    }

    #[test]
    fn config_file_chooses_the_theme() {
        // Getting as far as the terminal means that the theme was accepted.
        let message = error_with_config("valid", "theme: mine", &[]);
        assert!(message.starts_with("error: cannot open the terminal: "), "{}", message);

        let message = error_with_config("missing", "theme: missing", &[]);
        assert!(message.contains("icepick/config.yml: "), "{}", message);
        assert!(message.contains("icepick/themes/missing.yml: No such file"), "{}", message);

        let message = error_with_config("unknown", "them: mine", &[]);
        assert!(message.contains("config.yml: unknown option 'them'"), "{}", message);
    }

    #[test]
    fn theme_option_overrides_the_config_file() {
        let message = error_with_config("override", "theme: missing", &["--theme", "mine"]);
        assert!(message.starts_with("error: cannot open the terminal: "), "{}", message);
    }
}
