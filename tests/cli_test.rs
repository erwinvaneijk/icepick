extern crate libc;

#[cfg(test)]
mod tests {
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Output, Stdio};

    fn icepick(options: &[&str]) -> Output {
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
            .env("XDG_CONFIG_HOME", "/nonexistent")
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
}
