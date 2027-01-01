use crate::tty::IO;
use crossterm::event::KeyEvent;
use std::io::Result;

pub struct FakeIO {
    last: String,
    lines: Vec<String>,
    input: Vec<KeyEvent>,
}

impl FakeIO {
    pub fn new() -> FakeIO {
        FakeIO::new_with_input(vec![])
    }

    pub fn new_with_input(input: Vec<KeyEvent>) -> FakeIO {
        FakeIO {
            last: "fail".to_string(),
            lines: Vec::new(),
            input,
        }
    }
}

impl Default for FakeIO {
    fn default() -> Self {
        FakeIO::new_with_input(vec![])
    }
}

impl IO for FakeIO {
    fn write(&mut self, line: &str) -> Result<()> {
        self.last = line.to_string();
        self.lines.push(line.to_string());
        Ok(())
    }

    fn read(&mut self) -> Option<KeyEvent> {
        self.input.pop()
    }

    fn lines(&self) -> Vec<String> {
        self.lines.clone()
    }

    fn last(&self) -> &str {
        self.last.as_ref()
    }

    fn dimensions(&self) -> (usize, usize) {
        (50, 50)
    }

    fn reset(&self) {}
}
