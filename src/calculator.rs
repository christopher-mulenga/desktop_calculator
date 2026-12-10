//! The calculation engine. It knows nothing about windows or buttons:
//! it takes text such as "2+3×4" and returns a result or an error.
//!
//! Grammar (lowest precedence first), which is what gives us correct operator precedence:
//!   expression := term (('+' | '-') term)*
//!   term       := unary (('×' | '÷') unary)*
//!   unary      := ('-' | '+') unary | postfix
//!   postfix    := number '%'*          ("50%" means 0.5)

use std::fmt;

/// Everything that can go wrong. Using an enum (instead of strings) lets the
/// compiler make sure we handle every case.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CalcError {
    DivisionByZero,
    InvalidExpression,
    ResultTooLarge,
}

// `Display` controls how the error is shown to the user via `.to_string()`.
impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let message = match self {
            CalcError::DivisionByZero => "Cannot divide by zero",
            CalcError::InvalidExpression => "Invalid expression",
            CalcError::ResultTooLarge => "Result too large",
        };
        write!(f, "{}", message)
    }
}

/// Evaluate an expression and return the result as display-ready text.
pub fn calculate(expression: &str) -> Result<String, CalcError> {
    let value = evaluate(expression)?; // `?` returns early if there is an error
    format_number(value)
}

/// Evaluate an expression to an `f64`.
pub fn evaluate(expression: &str) -> Result<f64, CalcError> {
    let mut parser = Parser::new(expression);
    let value = parser.parse_expression()?;
    // If characters are left over (e.g. "5 5"), the expression was malformed.
    if parser.peek().is_some() {
        return Err(CalcError::InvalidExpression);
    }
    if !value.is_finite() {
        return Err(CalcError::ResultTooLarge);
    }
    Ok(value)
}

/// Turn a number into text without floating-point noise:
/// 0.1+0.2 is really 0.30000000000000004, but we show "0.3".
pub fn format_number(value: f64) -> Result<String, CalcError> {
    if !value.is_finite() || value.abs() >= 1e15 {
        return Err(CalcError::ResultTooLarge);
    }
    let mut text = format!("{:.10}", value); // at most 10 decimal places
    if text.contains('.') {
        while text.ends_with('0') {
            text.pop();
        }
        if text.ends_with('.') {
            text.pop();
        }
    }
    if text == "-0" {
        text = "0".to_string();
    }
    Ok(text)
}

/// A tiny "recursive descent" parser: one method per grammar rule above.
struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn new(text: &str) -> Self {
        Parser {
            chars: text.chars().filter(|c| !c.is_whitespace()).collect(),
            pos: 0,
        }
    }

    /// Look at the next character without consuming it.
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn parse_expression(&mut self) -> Result<f64, CalcError> {
        let mut value = self.parse_term()?;
        while let Some(op) = self.peek() {
            if op == '+' || op == '-' {
                self.pos += 1;
                let rhs = self.parse_term()?;
                if op == '+' {
                    value += rhs;
                } else {
                    value -= rhs;
                }
            } else {
                break;
            }
        }
        Ok(value)
    }

    fn parse_term(&mut self) -> Result<f64, CalcError> {
        let mut value = self.parse_unary()?;
        while let Some(op) = self.peek() {
            if op == '×' || op == '÷' {
                self.pos += 1;
                let rhs = self.parse_unary()?;
                if op == '×' {
                    value *= rhs;
                } else {
                    if rhs == 0.0 {
                        return Err(CalcError::DivisionByZero);
                    }
                    value /= rhs;
                }
            } else {
                break;
            }
        }
        Ok(value)
    }

    fn parse_unary(&mut self) -> Result<f64, CalcError> {
        match self.peek() {
            Some('-') => {
                self.pos += 1;
                Ok(-self.parse_unary()?)
            }
            Some('+') => {
                self.pos += 1;
                self.parse_unary()
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<f64, CalcError> {
        let mut value = self.parse_number()?;
        while self.peek() == Some('%') {
            self.pos += 1;
            value /= 100.0;
        }
        Ok(value)
    }

    fn parse_number(&mut self) -> Result<f64, CalcError> {
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c.is_ascii_digit() || c == '.' {
                self.pos += 1;
            } else {
                break;
            }
        }
        if start == self.pos {
            return Err(CalcError::InvalidExpression);
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        // "1.2.3" or "." fail to parse and become an error instead of a crash.
        text.parse::<f64>().map_err(|_| CalcError::InvalidExpression)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn basic_arithmetic() {
        assert!(approx(evaluate("2+3").unwrap(), 5.0));
        assert!(approx(evaluate("7-10").unwrap(), -3.0));
        assert!(approx(evaluate("6×7").unwrap(), 42.0));
        assert!(approx(evaluate("10÷4").unwrap(), 2.5));
    }

    #[test]
    fn respects_operator_precedence() {
        assert!(approx(evaluate("2+3×4").unwrap(), 14.0));
        assert!(approx(evaluate("10-4-3").unwrap(), 3.0)); // left to right
        assert!(approx(evaluate("100÷10÷2").unwrap(), 5.0));
        assert!(approx(evaluate("8÷2×4").unwrap(), 16.0));
    }

    #[test]
    fn negative_numbers() {
        assert_eq!(calculate("-5+2").unwrap(), "-3");
        assert_eq!(calculate("5×-3").unwrap(), "-15");
        assert_eq!(calculate("0×-1").unwrap(), "0"); // never "-0"
    }

    #[test]
    fn percentages() {
        assert_eq!(calculate("50%").unwrap(), "0.5");
        assert_eq!(calculate("200×10%").unwrap(), "20");
    }

    #[test]
    fn hides_floating_point_noise() {
        assert_eq!(calculate("0.1+0.2").unwrap(), "0.3");
        assert_eq!(calculate("1÷3").unwrap(), "0.3333333333");
        assert_eq!(calculate("2÷3").unwrap(), "0.6666666667");
        assert_eq!(calculate("2.5×4").unwrap(), "10");
    }

    #[test]
    fn division_by_zero_is_an_error() {
        assert_eq!(calculate("5÷0"), Err(CalcError::DivisionByZero));
        assert_eq!(calculate("1+2÷0"), Err(CalcError::DivisionByZero));
    }

    #[test]
    fn malformed_expressions_are_errors() {
        for bad in ["", "5+", "×5", "1.2.3", ".", "5 5", "abc", "5××3"] {
            assert_eq!(calculate(bad), Err(CalcError::InvalidExpression), "input: {bad:?}");
        }
    }

    #[test]
    fn huge_results_are_errors() {
        assert_eq!(
            calculate("999999999999×999999999999"),
            Err(CalcError::ResultTooLarge)
        );
    }
}
