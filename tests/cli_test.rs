extern crate libc;

#[cfg(test)]
mod tests {
    use std::fs::{self, File};
    use std::io::{Read, Write};
    use std::os::unix::io::FromRawFd;
    use std::os::unix::process::CommandExt;
    use std::process::{Command, Output, Stdio};
    use std::ptr::null_mut;
    use std::thread;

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

    // Only the flags that raw mode changes: macOS sets others, such as PENDIN, by itself.
    fn terminal_modes(terminal: i32) -> [libc::tcflag_t; 3] {
        let mut state: libc::termios = unsafe { std::mem::zeroed() };
        assert_eq!(unsafe { libc::tcgetattr(terminal, &mut state) }, 0);
        [
            state.c_lflag & (libc::ECHO | libc::ICANON | libc::ISIG),
            state.c_iflag & libc::ICRNL,
            state.c_oflag & libc::OPOST,
        ]
    }

    /// Types the keys in a real terminal and returns the exit code and what icepick prints.
    fn pick(lines: &str, keys: &str) -> (Option<i32>, String) {
        let (mut master, mut slave) = (0, 0);
        let size = libc::winsize { ws_row: 24, ws_col: 80, ws_xpixel: 0, ws_ypixel: 0 };
        unsafe {
            assert_eq!(libc::openpty(&mut master, &mut slave, null_mut(), null_mut(), null_mut()), 0);
            assert_eq!(libc::ioctl(slave, libc::TIOCSWINSZ, &size), 0);
        }
        let original_modes = terminal_modes(slave);
        let mut command = Command::new(env!("CARGO_BIN_EXE_icepick"));
        unsafe {
            command.pre_exec(move || {
                libc::setsid();
                libc::ioctl(slave, libc::TIOCSCTTY as _, 0);
                Ok(())
            });
        }
        let mut icepick = command
            .env("XDG_CONFIG_HOME", "/nonexistent")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        icepick.stdin.take().unwrap().write_all(lines.as_bytes()).unwrap();

        let mut terminal = unsafe { File::from_raw_fd(master) };
        let mut screen = Vec::new();
        let mut buffer = [0; 1024];
        // The cursor is shown again when the list is complete.
        while !screen.ends_with(b"\x1b[?25h") {
            let length = terminal.read(&mut buffer).unwrap();
            screen.extend_from_slice(&buffer[..length]);
        }
        // The list ends on the last row, so the size of the window is known.
        assert!(String::from_utf8_lossy(&screen).contains("\x1b[24;1H"));
        assert_ne!(terminal_modes(slave), original_modes);
        terminal.write_all(keys.as_bytes()).unwrap();
        // Keep reading, so icepick never has to wait for the terminal.
        thread::spawn(move || while terminal.read(&mut buffer).is_ok_and(|length| length > 0) {});

        let output = icepick.wait_with_output().unwrap();
        assert_eq!(terminal_modes(slave), original_modes);
        (output.status.code(), String::from_utf8(output.stdout).unwrap())
    }

    #[test]
    fn understands_the_keys_of_a_real_terminal() {
        let lines = "one\ntwo\nthree\ncafé\n";
        for (keys, expected) in [
            ("\x1b[B\x1b[B\x1b[A\r", "two\n"),
            // Some terminals send this form, depending on their mode.
            ("\x1bOB\x1bOB\x1bOA\r", "two\n"),
            ("\x0e\x0e\x10\r", "two\n"),
            ("\x1b[6~\r", "café\n"),
            ("\x06\x02\r", "one\n"),
            // A newline works as Enter too.
            ("\x1b[B\n", "two\n"),
            ("é\r", "café\n"),
            ("x\x7fth\r", "three\n"),
            ("\x1b[D\x1b[3~\x1b[B\r", "two\n"),
        ] {
            assert_eq!(pick(lines, keys), (Some(0), expected.to_string()), "{:?}", keys);
        }
    }

    #[test]
    fn ctrl_c_stops_without_a_selection() {
        assert_eq!(pick("one\ntwo\n", "\x03"), (Some(130), String::new()));
    }
}
