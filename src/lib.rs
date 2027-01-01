#![allow(missing_copy_implementations)]

extern crate crossterm;
extern crate keybinds;
extern crate libc;
extern crate yaml_rust2;

pub mod score;
pub mod search;
pub mod renderer;

pub mod tty;
pub mod fake_tty;

pub mod ansi;
pub mod text;
pub mod theme;

pub mod screen;
