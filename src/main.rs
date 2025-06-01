#![cfg_attr(not(feature = "console"), windows_subsystem = "windows")]

use crate::res::RESOURCES;
use crate::res_ids::IDS_APP_ALREADY_RUNNING;
use crate::ui::App;
use crate::util::{check_app_running, warn_message};

mod raw_input;
mod res;
mod res_ids;
mod ui;
mod util;

fn main() {
    native_windows_gui::init().expect("Failed to init Native Windows GUI");

    if check_app_running().is_err() {
        warn_message(rs!(IDS_APP_ALREADY_RUNNING));
        return;
    }

    App::run();
}
