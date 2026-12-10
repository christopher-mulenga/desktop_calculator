//! Everything the user can *do* is described by the `Action` enum.
//! Both the on-screen buttons (ui.rs) and the keyboard (this file) produce
//! `Action`s, so the rest of the program only has to understand one list.

use eframe::egui;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    Digit(u8),     // 0-9
    Decimal,       // .
    Operator(char), // '+', '-', '×' or '÷'
    Percent,
    ToggleSign, // +/-
    Backspace,
    Clear, // AC
    Equals,
}

/// Look at this frame's keyboard events and turn them into `Action`s.
pub fn keyboard_actions(ctx: &egui::Context) -> Vec<Action> {
    let mut actions = Vec::new();

    ctx.input(|input| {
        for event in &input.events {
            match event {
                // Typed characters (digits, + - * / . % = ...).
                egui::Event::Text(text) => {
                    for c in text.chars() {
                        if let Some(action) = action_for_char(c) {
                            actions.push(action);
                        }
                    }
                }
                // Special keys that don't produce text.
                egui::Event::Key { key, pressed: true, .. } => match key {
                    egui::Key::Enter => actions.push(Action::Equals),
                    egui::Key::Backspace => actions.push(Action::Backspace),
                    egui::Key::Escape => actions.push(Action::Clear),
                    _ => {}
                },
                _ => {}
            }
        }
    });

    actions
}

fn action_for_char(c: char) -> Option<Action> {
    match c {
        '0'..='9' => Some(Action::Digit(c as u8 - b'0')),
        '.' | ',' => Some(Action::Decimal),
        '+' => Some(Action::Operator('+')),
        '-' => Some(Action::Operator('-')),
        '*' | 'x' | 'X' | '×' => Some(Action::Operator('×')),
        '/' | '÷' => Some(Action::Operator('÷')),
        '%' => Some(Action::Percent),
        '=' => Some(Action::Equals),
        _ => None,
    }
}
