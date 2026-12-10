# Desktop Calculator

A lightweight Windows desktop calculator built with Rust and
[egui](https://github.com/emilk/egui) / eframe. It provides a clean, resizable
interface, keyboard support, and expression evaluation with standard operator
precedence. Calculations run locally; the app does not require a browser or
network connection.

## Requirements

- Rust and Cargo, available through [rustup](https://rustup.rs)
- On Windows, the Visual Studio C++ Build Tools

Cargo downloads the Rust dependencies the first time you build.

## Run

```powershell
cargo run
```

## Test and build

```powershell
cargo test
cargo build --release
```

The release executable is created at
`target\release\desktop_calculator.exe`.

## Features

- Addition, subtraction, multiplication, and division with operator precedence
- Percent, decimal, sign toggle, clear, delete, and equals operations
- Clean decimal results (for example, `0.1 + 0.2` displays `0.3`)
- Clear on-screen feedback for invalid expressions and division by zero
- A resizable window with a layout that scales to fit

## Keyboard

| Keys | Action |
|---|---|
| `0-9`, `.` | Enter digits and decimals |
| `+`, `-`, `*`, `/` or `x` | Enter an operator |
| `%` | Percent |
| `Enter` or `=` | Calculate |
| `Backspace` | Delete the last character |
| `Esc` | Clear |

## Project layout

| File | Description |
|---|---|
| `src/main.rs` | Starts the application window |
| `src/app.rs` | Calculator state and action handling |
| `src/calculator.rs` | Expression parsing and evaluation |
| `src/input.rs` | Actions and keyboard input |
| `src/ui.rs` | Calculator display and buttons |

## License

This project is licensed under the [MIT License](LICENSE).
