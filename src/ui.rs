//! Drawing. `draw` paints the display and the buttons for the current frame
//! and tells the caller which button (if any) was clicked.

use eframe::egui::{self, Align2, Color32, FontId, Sense, Vec2};

use crate::app::CalculatorApp;
use crate::input::Action;

const DISPLAY_BG: Color32 = Color32::from_rgb(18, 18, 20);
const NUMBER_BG: Color32 = Color32::from_rgb(52, 52, 56);
const FUNCTION_BG: Color32 = Color32::from_rgb(82, 82, 88);
const OPERATOR_BG: Color32 = Color32::from_rgb(255, 149, 0);

#[derive(Clone, Copy)]
enum Kind {
    Number,
    Function,
    Operator,
}

// The button grid: (label, action, colour group). 5 rows of 4.
static LAYOUT: [[(&str, Action, Kind); 4]; 5] = [
    [
        ("AC", Action::Clear, Kind::Function),
        ("DEL", Action::Backspace, Kind::Function),
        ("%", Action::Percent, Kind::Function),
        ("÷", Action::Operator('÷'), Kind::Operator),
    ],
    [
        ("7", Action::Digit(7), Kind::Number),
        ("8", Action::Digit(8), Kind::Number),
        ("9", Action::Digit(9), Kind::Number),
        ("×", Action::Operator('×'), Kind::Operator),
    ],
    [
        ("4", Action::Digit(4), Kind::Number),
        ("5", Action::Digit(5), Kind::Number),
        ("6", Action::Digit(6), Kind::Number),
        ("-", Action::Operator('-'), Kind::Operator),
    ],
    [
        ("1", Action::Digit(1), Kind::Number),
        ("2", Action::Digit(2), Kind::Number),
        ("3", Action::Digit(3), Kind::Number),
        ("+", Action::Operator('+'), Kind::Operator),
    ],
    [
        ("+/-", Action::ToggleSign, Kind::Function),
        ("0", Action::Digit(0), Kind::Number),
        (".", Action::Decimal, Kind::Number),
        ("=", Action::Equals, Kind::Operator),
    ],
];

/// Draw everything; return the action of the button clicked this frame, if any.
pub fn draw(ui: &mut egui::Ui, app: &CalculatorApp) -> Option<Action> {
    let spacing = 10.0;
    ui.spacing_mut().item_spacing = Vec2::splat(spacing);

    // Work out sizes from the space we have, so the layout follows window resizing.
    let available = ui.available_size();
    let display_height = (available.y * 0.26).clamp(90.0, 200.0);
    let button_width = ((available.x - spacing * 3.0) / 4.0).max(30.0);
    let button_height = ((available.y - display_height - spacing * 5.0) / 5.0).max(30.0);
    let button_size = Vec2::new(button_width, button_height);
    let font_size = (button_height * 0.38).min(button_width * 0.45).clamp(14.0, 34.0);

    // Display area.
    let (display_rect, _) = ui.allocate_exact_size(Vec2::new(available.x, display_height), Sense::hover());
    draw_display(ui, display_rect, app);

    // Buttons.
    let mut clicked = None;
    for row in LAYOUT.iter() {
        ui.horizontal(|ui| {
            for &(label, action, kind) in row.iter() {
                if calc_button(ui, button_size, label, kind, font_size) {
                    clicked = Some(action);
                }
            }
        });
    }
    clicked
}

fn draw_display(ui: &egui::Ui, rect: egui::Rect, app: &CalculatorApp) {
    let painter = ui.painter();
    painter.rect_filled(rect, 16.0, DISPLAY_BG);

    let padding = 14.0;

    // Previous expression: small and grey, top right.
    let small = (rect.height() * 0.14).clamp(13.0, 20.0);
    painter.text(
        rect.right_top() + Vec2::new(-padding, padding),
        Align2::RIGHT_TOP,
        &app.previous,
        FontId::proportional(small),
        Color32::from_gray(140),
    );

    // Main text: shrinks if it would be too wide for the display.
    let text = app.display_text();
    let base = (rect.height() * 0.42).clamp(28.0, 64.0);
    let chars = text.chars().count().max(1) as f32;
    let fit = (rect.width() - padding * 2.0) / (chars * 0.58);
    let size = base.min(fit).max(16.0);
    let colour = if app.error.is_some() {
        Color32::from_rgb(255, 110, 100)
    } else {
        Color32::WHITE
    };
    painter.text(
        rect.right_bottom() + Vec2::new(-padding, -padding),
        Align2::RIGHT_BOTTOM,
        text,
        FontId::proportional(size),
        colour,
    );
}

/// Draw one rounded button; returns true if it was clicked this frame.
fn calc_button(ui: &mut egui::Ui, size: Vec2, label: &str, kind: Kind, font_size: f32) -> bool {
    // Buttons shouldn't take keyboard focus, otherwise Enter would "click" the last button again.
    let mut sense = Sense::click();
    sense.focusable = false;
    let (rect, response) = ui.allocate_exact_size(size, sense);

    let base = match kind {
        Kind::Number => NUMBER_BG,
        Kind::Function => FUNCTION_BG,
        Kind::Operator => OPERATOR_BG,
    };
    // Subtle feedback: lighter on hover, darker while pressed.
    let fill = if response.is_pointer_button_down_on() {
        shift(base, -25)
    } else if response.hovered() {
        shift(base, 18)
    } else {
        base
    };

    ui.painter().rect_filled(rect, 12.0, fill);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(font_size),
        Color32::WHITE,
    );

    response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Make a colour lighter (positive) or darker (negative).
fn shift(c: Color32, amount: i16) -> Color32 {
    let adjust = |v: u8| (v as i16 + amount).clamp(0, 255) as u8;
    Color32::from_rgb(adjust(c.r()), adjust(c.g()), adjust(c.b()))
}
