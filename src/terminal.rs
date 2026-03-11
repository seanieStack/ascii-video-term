use crossterm::{execute, terminal};

pub fn setup() {
    terminal::enable_raw_mode().expect("failed to enable raw mode");
    execute!(
        std::io::stdout(),
        terminal::EnterAlternateScreen,
        crossterm::cursor::Hide,
    )
    .unwrap();
}

pub fn restore() {
    execute!(
        std::io::stdout(),
        crossterm::cursor::Show,
        terminal::LeaveAlternateScreen,
    )
    .unwrap();
    terminal::disable_raw_mode().ok();
}

pub fn size() -> (u16, u16) {
    use terminal_size::{terminal_size, Height, Width};
    if let Some((Width(w), Height(h))) = terminal_size() {
        (w, h)
    } else {
        eprintln!("Unable to get terminal size");
        std::process::exit(1);
    }
}