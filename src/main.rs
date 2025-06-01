use crate::ui::App;
use crate::util::{check_app_running, warn_message};

mod raw_input;
mod ui;
mod util;

fn main() {
    native_windows_gui::init().expect("Failed to init Native Windows GUI");

    if check_app_running().is_err() {
        warn_message("Application is already running");
        return;
    }

    App::run();
}
