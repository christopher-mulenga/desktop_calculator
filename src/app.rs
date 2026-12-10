//! The application state and the rules for how each `Action` changes it.

use eframe::egui;

use crate::calculator;
use crate::input::{self, Action};
use crate::ui;

const OPERATORS: [char; 4] = ['+', '-', '×', '÷'];

pub struct CalculatorApp {
    /// What the user is typing, e.g. "12+3×4".
    pub expression: String,
    /// The last finished calculation, e.g. "12+3×4 =".
    pub previous: String,
    /// If set, shown instead of the expression.
    pub error: Option<String>,
    /// True right after "=": typing a digit starts fresh, an operator continues.
    just_evaluated: bool,
}

impl Default for CalculatorApp {
    fn default() -> Self {
        CalculatorApp {
            expression: String::new(),
            previous: String::new(),
            error: None,
            just_evaluated: false,
        }
    }
}

// eframe calls `update` once per frame (and again after every input event).
impl eframe::App for CalculatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1. Keyboard -> actions.
        for action in input::keyboard_actions(ctx) {
            self.apply(action);
        }

        // 2. Draw the UI. `ui::draw` returns the action of a clicked button (if any).
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(28, 28, 30))
                    .inner_margin(16.0),
            )
            .show(ctx, |panel_ui| {
                if let Some(action) = ui::draw(panel_ui, self) {
                    self.apply(action);
                }
            });
    }
}

impl CalculatorApp {
    /// The big text on the display.
    pub fn display_text(&self) -> &str {
        if let Some(message) = &self.error {
            message.as_str()
        } else if self.expression.is_empty() {
            "0"
        } else {
            self.expression.as_str()
        }
    }

    /// The single entry point used by both buttons and keyboard.
    pub fn apply(&mut self, action: Action) {
        // After an error, the next input starts fresh. Only digits and "."
        // carry on into the new calculation; everything else is swallowed.
        if self.error.is_some() {
            self.clear();
            if !matches!(action, Action::Digit(_) | Action::Decimal) {
                return;
            }
        }

        match action {
            Action::Digit(d) => self.press_digit(d),
            Action::Decimal => self.press_decimal(),
            Action::Operator(op) => self.press_operator(op),
            Action::Percent => self.press_percent(),
            Action::ToggleSign => self.toggle_sign(),
            Action::Backspace => {
                self.just_evaluated = false;
                self.expression.pop(); // removes one character (pop on an empty String does nothing)
            }
            Action::Clear => self.clear(),
            Action::Equals => self.equals(),
        }
    }

    fn clear(&mut self) {
        self.expression.clear();
        self.previous.clear();
        self.error = None;
        self.just_evaluated = false;
    }

    /// The number currently being typed: everything after the last operator.
    fn current_number(&self) -> &str {
        match self
            .expression
            .char_indices()
            .rev()
            .find(|(_, c)| OPERATORS.contains(c))
        {
            Some((i, c)) => &self.expression[i + c.len_utf8()..],
            None => &self.expression,
        }
    }

    /// If we just showed a result and the user types a new number, start over.
    fn begin_number(&mut self) {
        if self.just_evaluated {
            self.expression.clear();
            self.previous.clear();
            self.just_evaluated = false;
        }
    }

    fn press_digit(&mut self, digit: u8) {
        self.begin_number();
        if self.expression.ends_with('%') {
            return; // "50%5" makes no sense
        }
        if self.current_number() == "0" {
            self.expression.pop(); // replace a lone leading zero: "0" then "5" -> "5"
        }
        self.expression.push((b'0' + digit) as char);
    }

    fn press_decimal(&mut self) {
        self.begin_number();
        if self.expression.ends_with('%') {
            return;
        }
        let (has_dot, is_empty) = {
            let current = self.current_number();
            (current.contains('.'), current.is_empty())
        };
        if has_dot {
            return; // only one decimal point per number
        }
        if is_empty {
            self.expression.push_str("0.");
        } else {
            self.expression.push('.');
        }
    }

    fn press_operator(&mut self, op: char) {
        self.just_evaluated = false; // keep the result and carry on calculating with it
        // Pressing two operators in a row replaces the first one.
        while self
            .expression
            .chars()
            .last()
            .map_or(false, |c| OPERATORS.contains(&c))
        {
            self.expression.pop();
        }
        if self.expression.is_empty() {
            // Nothing before it: only a leading minus makes sense ("-5").
            if op == '-' {
                self.expression.push('-');
            }
            return;
        }
        self.expression.push(op);
    }

    fn press_percent(&mut self) {
        self.just_evaluated = false;
        if let Some(last) = self.expression.chars().last() {
            if last.is_ascii_digit() || last == '%' {
                self.expression.push('%');
            }
        }
    }

    /// Flip the sign of the number being typed ("5+3" becomes "5-3", "5×3" becomes "5×-3").
    fn toggle_sign(&mut self) {
        self.just_evaluated = false;
        let mut chars: Vec<char> = self.expression.chars().collect();
        match chars.last() {
            None => return,
            Some(last) if OPERATORS.contains(last) => return,
            _ => {}
        }

        // Find where the current number starts.
        let mut start = chars.len();
        while start > 0 && !OPERATORS.contains(&chars[start - 1]) {
            start -= 1;
        }

        if start == 0 {
            chars.insert(0, '-');
        } else {
            match chars[start - 1] {
                '-' => {
                    // A minus at the very start or after another operator is a sign; otherwise it's subtraction.
                    let is_sign = start - 1 == 0 || OPERATORS.contains(&chars[start - 2]);
                    if is_sign {
                        chars.remove(start - 1);
                    } else {
                        chars[start - 1] = '+';
                    }
                }
                '+' => chars[start - 1] = '-',
                _ => chars.insert(start, '-'), // after × or ÷
            }
        }
        self.expression = chars.into_iter().collect();
    }

    fn equals(&mut self) {
        let mut expr = self.expression.clone();
        // Ignore a dangling operator: "5+" is treated as "5".
        while expr.chars().last().map_or(false, |c| OPERATORS.contains(&c)) {
            expr.pop();
        }
        if expr.is_empty() {
            return;
        }

        match calculator::calculate(&expr) {
            Ok(result) => {
                self.previous = format!("{} =", expr);
                self.expression = result;
                self.just_evaluated = true;
            }
            Err(error) => {
                self.previous = expr;
                self.expression.clear();
                self.error = Some(error.to_string());
                self.just_evaluated = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(app: &mut CalculatorApp, actions: &[Action]) {
        for &a in actions {
            app.apply(a);
        }
    }
    use Action::*;

    #[test]
    fn full_calculation() {
        let mut app = CalculatorApp::default();
        press(&mut app, &[Digit(2), Operator('+'), Digit(3), Operator('×'), Digit(4), Equals]);
        assert_eq!(app.expression, "14");
        assert_eq!(app.previous, "2+3×4 =");
    }

    #[test]
    fn division_by_zero_shows_error_then_recovers() {
        let mut app = CalculatorApp::default();
        press(&mut app, &[Digit(1), Operator('÷'), Digit(0), Equals]);
        assert_eq!(app.display_text(), "Cannot divide by zero");
        press(&mut app, &[Digit(5)]);
        assert_eq!(app.error, None);
        assert_eq!(app.display_text(), "5");
    }

    #[test]
    fn leading_zeros_and_decimals() {
        let mut app = CalculatorApp::default();
        press(&mut app, &[Digit(0), Digit(0), Digit(5)]);
        assert_eq!(app.expression, "5");
        app.apply(Clear);
        press(&mut app, &[Decimal, Digit(5)]);
        assert_eq!(app.expression, "0.5");
        app.apply(Clear);
        press(&mut app, &[Digit(1), Decimal, Digit(2), Decimal, Digit(3)]);
        assert_eq!(app.expression, "1.23");
    }

    #[test]
    fn consecutive_operators_are_replaced() {
        let mut app = CalculatorApp::default();
        press(&mut app, &[Digit(5), Operator('+'), Operator('×'), Digit(3), Equals]);
        assert_eq!(app.expression, "15");
    }

    #[test]
    fn toggle_sign_and_backspace() {
        let mut app = CalculatorApp::default();
        press(&mut app, &[Digit(5), ToggleSign]);
        assert_eq!(app.expression, "-5");
        app.apply(ToggleSign);
        assert_eq!(app.expression, "5");
        press(&mut app, &[Digit(2), Backspace]);
        assert_eq!(app.expression, "5");
        press(&mut app, &[Operator('+'), Digit(3), ToggleSign]);
        assert_eq!(app.expression, "5-3");
    }

    #[test]
    fn result_can_be_continued_or_replaced() {
        let mut app = CalculatorApp::default();
        press(&mut app, &[Digit(2), Operator('+'), Digit(2), Equals, Operator('+'), Digit(1), Equals]);
        assert_eq!(app.expression, "5");
        press(&mut app, &[Digit(7)]);
        assert_eq!(app.expression, "7");
    }

    #[test]
    fn percent() {
        let mut app = CalculatorApp::default();
        press(&mut app, &[Digit(5), Digit(0), Percent, Equals]);
        assert_eq!(app.expression, "0.5");
    }
}
