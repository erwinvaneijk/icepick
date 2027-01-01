use libc::{c_int, c_ulong, c_ushort};
use std::fs::{File, OpenOptions};
use std::io::prelude::*;
use std::io::{Error, Result};
use std::os::unix::prelude::AsRawFd;
use std::path::Path;
use std::process::Command;
use std::process::Stdio;
use std::ptr::null_mut;

pub struct TTY {
    file: File,
    dimensions: (usize, usize),
    original_state: String,
}

pub trait IO {
    fn write(&mut self, line: &str) -> Result<()>;
    fn read(&mut self) -> Option<String>;
    fn last(&self) -> &str;
    fn lines(&self) -> Vec<String>;
    fn dimensions(&self) -> (usize, usize);
    fn reset(&self);
}

impl IO for TTY {
    fn write(&mut self, line: &str) -> Result<()> {
        self.file.write_all(line.as_bytes())
    }

    fn read(&mut self) -> Option<String> {
        read_key(&mut self.file, has_input)
    }

    fn last(&self) -> &str {
        "fail"
    }

    fn lines(&self) -> Vec<String> {
        vec!["fail".to_string()]
    }

    fn dimensions(&self) -> (usize, usize) {
        self.dimensions
    }

    fn reset(&self) {
        TTY::stty(&self.file, &[self.original_state.as_ref()]);
    }
}

impl TTY {
    pub fn new() -> Result<TTY> {
        let path = Path::new("/dev/tty");
        let file = OpenOptions::new()
            .read(true)
            .append(true)
            .open(path)?;
        let dimension = TTY::get_window_size(&file)?;
        let orig_state = TTY::previous_state(&file);

        TTY::no_echo_no_escaping(&file);

        Ok(TTY {
            original_state: orig_state,
            dimensions: dimension,
            file,
        })
    }

    fn get_window_size(file: &File) -> Result<(usize, usize)> {
        extern "C" {
            fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
        }
        #[cfg(any(target_os = "macos", target_os = "freebsd"))]
        const TIOCGWINSZ: c_ulong = 0x40087468;

        #[cfg(any(target_os = "linux", target_os = "android"))]
        const TIOCGWINSZ: c_ulong = 0x00005413;

        #[repr(C)]
        struct TermSize {
            rows: c_ushort,
            cols: c_ushort,
            x: c_ushort,
            y: c_ushort,
        }

        let mut size = TermSize {
            rows: 0,
            cols: 0,
            x: 0,
            y: 0,
        };
        if unsafe { ioctl(file.as_raw_fd(), TIOCGWINSZ, &mut size) } == 0 {
            Ok((size.cols as usize, size.rows as usize))
        } else {
            Err(Error::last_os_error())
        }
    }

    fn stty(file: &File, args: &[&str]) -> Option<String> {
        extern "C" {
            fn dup2(src: c_int, dst: c_int) -> c_int;
        }
        unsafe {
            // This is a hack until a replacement for InheritFd from old_io is available.
            let raw_fd = file.as_raw_fd();
            dup2(raw_fd, 0);
            match Command::new("stty")
                .args(args)
                .stdin(Stdio::inherit())
                .output()
            {
                Err(k) => {
                    panic!("{}", k)
                }
                Ok(output) => String::from_utf8(output.stdout).ok(),
            }
        }
    }

    fn no_echo_no_escaping(file: &File) {
        TTY::stty(file, &["-echo", "-icanon"]);
    }

    fn previous_state(file: &File) -> String {
        // stty rejects its own output if the trailing newline is still there.
        TTY::stty(file, &["-g"])
            .unwrap_or_default()
            .trim()
            .to_string()
    }
}

/// Reads one key. Keys such as the cursor keys send several characters, starting with Escape.
fn read_key<R: Read>(input: &mut R, has_input: impl Fn(&R) -> bool) -> Option<String> {
    let mut key = read_char(input)?;
    if key != "\u{1b}" {
        return Some(key);
    }
    // Nothing follows if it was the Escape key itself.
    while has_input(input) {
        key.push_str(&read_char(input)?);
        let complete = match key.as_bytes() {
            [_, b'[' | b'O'] => false,
            [_, b'[', .., last] => (0x40..=0x7e).contains(last),
            _ => true,
        };
        if complete {
            break;
        }
    }
    Some(key)
}

/// Waits briefly, because the rest of a key can arrive a little later.
fn has_input(file: &File) -> bool {
    let fd = file.as_raw_fd();
    let mut timeout = libc::timeval { tv_sec: 0, tv_usec: 50_000 };
    // Not poll: on macOS that does not work for /dev/tty.
    unsafe {
        let mut files: libc::fd_set = std::mem::zeroed();
        libc::FD_SET(fd, &mut files);
        libc::select(fd + 1, &mut files, null_mut(), null_mut(), &mut timeout) > 0
    }
}

fn read_char<R: Read>(input: &mut R) -> Option<String> {
    let mut buffer = [0; 4];
    input.read_exact(&mut buffer[..1]).ok()?;
    let length = match buffer[0] {
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => 1,
    };
    input.read_exact(&mut buffer[1..length]).ok()?;
    // Invalid input becomes U+FFFD: None would end the search and accept the selection.
    Some(String::from_utf8_lossy(&buffer[..length]).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::io::FromRawFd;

    #[test]
    fn reads_whole_characters() {
        let mut input = "aé€😀".as_bytes();
        for expected in ["a", "é", "€", "😀"] {
            assert_eq!(read_char(&mut input), Some(expected.to_string()));
        }
        assert_eq!(read_char(&mut input), None);
    }

    #[test]
    fn reads_whole_keys() {
        let keys = ["a", "\u{1b}[A", "\u{1b}OB", "\u{1b}[1;5C", "\u{1b}x", "é", "\u{1b}"];
        let source = keys.concat();
        let mut input = source.as_bytes();
        for expected in keys {
            assert_eq!(read_key(&mut input, |rest| !rest.is_empty()), Some(expected.to_string()));
        }
        assert_eq!(read_key(&mut input, |rest| !rest.is_empty()), None);
    }

    #[test]
    fn notices_whether_input_is_waiting() {
        let (mut master, mut slave) = (0, 0);
        let opened = unsafe {
            libc::openpty(&mut master, &mut slave, null_mut(), null_mut(), null_mut())
        };
        assert_eq!(opened, 0);
        let (mut master, slave) = unsafe { (File::from_raw_fd(master), File::from_raw_fd(slave)) };

        assert!(!has_input(&slave));
        master.write_all(b"a\n").unwrap();
        assert!(has_input(&slave));
    }

    #[test]
    fn invalid_input_does_not_end_the_search() {
        assert_eq!(read_char(&mut &[0xff][..]), Some("\u{fffd}".to_string()));
    }

    // Only a release build showed this bug: the optimiser assumed the size stayed 0.
    #[test]
    fn reads_the_window_size() {
        let (mut master, mut slave) = (0, 0);
        let size = libc::winsize { ws_row: 24, ws_col: 80, ws_xpixel: 0, ws_ypixel: 0 };
        let opened = unsafe {
            libc::openpty(&mut master, &mut slave, null_mut(), null_mut(), null_mut())
        };
        assert_eq!(opened, 0);
        let (_master, file) = unsafe { (File::from_raw_fd(master), File::from_raw_fd(slave)) };

        assert_eq!(unsafe { libc::ioctl(slave, libc::TIOCSWINSZ, &size) }, 0);
        assert_eq!(TTY::get_window_size(&file).unwrap(), (80, 24));
    }

    #[test]
    fn restores_the_terminal_state() {
        let (mut master, mut slave) = (0, 0);
        let opened = unsafe {
            libc::openpty(&mut master, &mut slave, null_mut(), null_mut(), null_mut())
        };
        assert_eq!(opened, 0);
        let (_master, file) = unsafe { (File::from_raw_fd(master), File::from_raw_fd(slave)) };

        let original_state = TTY::previous_state(&file);
        let original_modes = echo_and_line_mode(&file);
        TTY::no_echo_no_escaping(&file);
        assert_eq!(echo_and_line_mode(&file), 0);

        let tty = TTY { file, dimensions: (80, 24), original_state };
        tty.reset();
        assert_ne!(original_modes, 0);
        assert_eq!(echo_and_line_mode(&tty.file), original_modes);
    }

    // Only the flags we change: macOS sets others, such as PENDIN, by itself.
    fn echo_and_line_mode(file: &File) -> libc::tcflag_t {
        let mut state: libc::termios = unsafe { std::mem::zeroed() };
        assert_eq!(unsafe { libc::tcgetattr(file.as_raw_fd(), &mut state) }, 0);
        state.c_lflag & (libc::ECHO | libc::ICANON)
    }
}
