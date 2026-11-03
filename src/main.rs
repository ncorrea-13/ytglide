// Copyright (c) 2026 Nicolás Correa
// SPDX-License-Identifier: GPL-3.0-or-later

#![warn(clippy::unwrap_used)]

mod app;
mod config;
mod history;
mod ui;
mod yt;

use anyhow::Result;
use app::App;
use crossterm::event::{
    self, Event, KeyboardEnhancementFlags, PopKeyboardEnhancementFlags,
    PushKeyboardEnhancementFlags,
};
use crossterm::{execute, terminal::supports_keyboard_enhancement};
use ratatui::DefaultTerminal;
use ratatui_image::FontSize;
use ratatui_image::picker::{Picker, ProtocolType};
use std::io::stdout;
use std::time::Duration;

const TICK: Duration = Duration::from_millis(100);

fn main() -> Result<()> {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("ytglide {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    config::get();

    let mut terminal = ratatui::init();
    // ctrl+h is only told apart from Backspace by terminals with the kitty keyboard protocol.
    let enhanced = supports_keyboard_enhancement().unwrap_or(false)
        && execute!(
            stdout(),
            PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
        )
        .is_ok();
    let result = run(&mut terminal);
    if enhanced {
        let _ = execute!(stdout(), PopKeyboardEnhancementFlags);
    }
    ratatui::restore();

    result
}

fn terminal_cell_size() -> Option<FontSize> {
    let size = crossterm::terminal::window_size().ok()?;
    if size.width == 0 || size.height == 0 || size.columns == 0 || size.rows == 0 {
        return None;
    }
    Some(FontSize::new(
        size.width / size.columns,
        size.height / size.rows,
    ))
}

fn run(terminal: &mut DefaultTerminal) -> Result<()> {
    // Must run after entering the alternate screen and before reading events: it queries the terminal.
    let mut picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
    let requested = std::env::var("YTGLIDE_IMAGE_PROTOCOL").ok();
    match requested.as_deref().map(str::to_ascii_lowercase).as_deref() {
        Some("kitty") => picker.set_protocol_type(ProtocolType::Kitty),
        Some("iterm2") => picker.set_protocol_type(ProtocolType::Iterm2),
        Some("sixel") => picker.set_protocol_type(ProtocolType::Sixel),
        Some("halfblocks") => picker.set_protocol_type(ProtocolType::Halfblocks),
        _ => {}
    }
    let mut app = App::new(picker);
    app.load_history();
    if let Some(cell) = terminal_cell_size() {
        app.set_cell_size(cell);
    }
    let mut image_cells = ui::image_cells::ImageCells::default();

    loop {
        terminal.draw(|frame| {
            ui::draw(frame, &mut app);
            image_cells.release_stale(frame.buffer_mut());
        })?;

        if event::poll(TICK)? {
            match event::read()? {
                Event::Key(key) if key.kind == event::KeyEventKind::Press => app.handle_key(key),
                Event::Resize(..) => {
                    if let Some(cell) = terminal_cell_size() {
                        app.set_cell_size(cell);
                    }
                }
                _ => {}
            }
        }
        app.on_tick();

        if app.should_quit {
            break;
        }
    }
    app.stop_player();

    Ok(())
}
