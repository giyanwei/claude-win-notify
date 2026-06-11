#![windows_subsystem = "windows"]

mod error;
mod focus;
mod log;
mod window;

fn main() {
    let uri = std::env::args().nth(1).unwrap_or_default();
    if uri.is_empty() {
        return;
    }
    focus::handle_focus(&uri);
}
