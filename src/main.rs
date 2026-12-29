#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use crate::raw_input::{handle_raw_input_message, register_raw_input_devices};
use crate::res_ids::{IDI_ICON_APP, IDS_APP_ALREADY_RUNNING, IDS_APP_TITLE, IDS_EXIT};
use safe_windows::app::{acquire_mutex, run_app, show_warning, Application};
use safe_windows::embed::{res_icon, res_string};
use safe_windows::menu::{add_menu_item, create_menu, show_menu};
use safe_windows::tray::create_tray_icon;
use safe_windows::window::{create_window, destroy_window};
use windows::Win32::Foundation::{HMODULE, HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{HICON, HMENU, WM_APP, WM_LBUTTONUP, WM_RBUTTONUP};
use windows::core::Free;

mod raw_input;
mod res_ids;

const ID_TRAY_ICON: usize = 1001;
const ID_APP_QUIT: u32 = 1002;
const WM_TRAY: u32 = WM_APP + 2;

#[derive(Default)]
struct App {
    icon: HICON,
    menu: HMENU,
    last_raw_message: u32,
}

impl Drop for App {
    fn drop(&mut self) {
        unsafe { self.icon.free() }
    }
}

impl Application for App {
    fn get_name(&self) -> &str {
        "RemoteC"
    }

    fn create_main_window(&mut self, module: HMODULE, class: &str) -> HWND {
        self.icon = res_icon(module.into(), IDI_ICON_APP, None);
        self.menu = create_menu();
        add_menu_item(self.menu, ID_APP_QUIT, &res_string(IDS_EXIT), false);

        let window = create_window(module, class, "RemoteC");
        create_tray_icon(
            window,
            ID_TRAY_ICON,
            WM_TRAY,
            self.icon,
            &res_string(IDS_APP_TITLE),
        );
        register_raw_input_devices(window);

        window
    }

    fn handle_message(&mut self, window: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> bool {
        match msg {
            WM_TRAY => {
                let event = (lp.0 & 0xFFFF) as u32;
                if event == WM_RBUTTONUP {
                    self.on_tray_button_click(window);
                } else if event == WM_LBUTTONUP {
                    self.on_tray_button_click(window);
                }
                true
            }
            _ => handle_raw_input_message(window, msg, wp, lp, &mut self.last_raw_message),
        }
    }
}

impl App {
    pub(crate) fn on_tray_button_click(&self, window: HWND) {
        let selected = show_menu(self.menu, window);
        if selected == ID_APP_QUIT {
            destroy_window(window);
        }
    }
}

fn main() {
    if acquire_mutex("8e72fdab-0h7f-4f01-8dc2-6747b74a2a94").unwrap() {
        show_warning(None, &res_string(IDS_APP_ALREADY_RUNNING));
        return;
    }

    run_app(App::default());
}
