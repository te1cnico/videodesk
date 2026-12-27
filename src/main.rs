#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]

mod author;
mod hud;
mod i18n;
mod logic;
mod theme;

#[cfg(windows)]
mod gif;
#[cfg(windows)]
mod app;
#[cfg(windows)]
mod desktop;
#[cfg(windows)]
mod panel;
#[cfg(windows)]
mod player;
#[cfg(windows)]
mod system;
#[cfg(windows)]
mod update;

#[cfg(windows)]
fn main() {
    app::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("VideoDesk funciona apenas no Windows 10 e 11.");
}
