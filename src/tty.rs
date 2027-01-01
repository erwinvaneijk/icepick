use crossterm::event::{self, Event, KeyEvent};
use crossterm::terminal;
use std::fs::{File, OpenOptions};
use std::io::prelude::*;
use std::io::Result;
use std::time::Duration;

pub struct TTY {
    file: File,
    dimensions: (usize, usize),
}

pub trait IO {
    fn write(&mut self, line: &str) -> Result<()>;
    fn read(&mut self) -> Option<KeyEvent>;
    fn last(&self) -> &str;
    fn lines(&self) -> Vec<String>;
    fn dimensions(&self) -> (usize, usize);
    fn reset(&self);
}

impl IO for TTY {
    fn write(&mut self, line: &str) -> Result<()> {
        self.file.write_all(line.as_bytes())
    }

    fn read(&mut self) -> Option<KeyEvent> {
        loop {
            // crossterm keeps waiting when the terminal is gone, so check that every second.
            while !event::poll(Duration::from_secs(1)).ok()? {
                terminal::window_size().ok()?;
            }
            // Other events, such as a new window size, are not used.
            if let Event::Key(key) = event::read().ok()? {
                return Some(key);
            }
        }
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
        // Nothing more can be done if the terminal is gone.
        let _ = terminal::disable_raw_mode();
    }
}

impl TTY {
    pub fn new() -> Result<TTY> {
        let file = OpenOptions::new().append(true).open("/dev/tty")?;
        let size = terminal::window_size()?;
        terminal::enable_raw_mode()?;

        Ok(TTY {
            file,
            dimensions: (size.columns as usize, size.rows as usize),
        })
    }
}
