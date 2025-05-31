use crate::raw_input::register_raw_input_devices;
use crate::util::check_app_running;
use native_windows_gui::{
    dispatch_thread_events, message, stop_thread_dispatch, GlobalCursor, Menu, MenuItem, MessageButtons,
    MessageIcons, MessageParams, MessageWindow, NativeUi, TrayNotification,
};
use windows::Win32::Foundation::HWND;

#[derive(Default)]
pub struct App {
    window: MessageWindow,
    tray: TrayNotification,
    tray_menu: Menu,
    exit_menu_item: MenuItem,
}

impl App {
    fn on_app_init(&self) {
        let raw_hwnd = self.window.handle.hwnd().unwrap();
        register_raw_input_devices(HWND(raw_hwnd as _)).unwrap();
    }

    fn on_app_exit(&self) {
        stop_thread_dispatch();
    }

    fn on_show_menu(&self) {
        let (x, y) = GlobalCursor::position();
        self.tray_menu.popup(x, y);
    }
}

pub(crate) fn run_main() -> Result<(), String> {
    native_windows_gui::init().expect("Failed to init Native Windows GUI");

    check_app_running().map_err(|e| {
        warn_message("Application is already running");
        e
    })?;

    /* do not remove `let _ui`! */
    let _ui = App::build_ui(App::default()).expect("Failed to build UI");

    dispatch_thread_events();

    Ok(())
}

fn warn_message(text: &str) {
    message(&MessageParams {
        title: "Remote control",
        content: text,
        buttons: MessageButtons::Ok,
        icons: MessageIcons::Warning,
    });
}

mod app_ui {
    use crate::raw_input::handle_raw_input_event;
    use crate::ui::App;
    use native_windows_gui::{
        bind_raw_event_handler, full_bind_event_handler, unbind_event_handler, unbind_raw_event_handler, EventHandler, Icon, Menu, MenuItem,
        MessageWindow, NativeUi, NwgError, RawEventHandler,
        TrayNotification,
    };
    use std::cell::RefCell;
    use std::ops::Deref;
    use std::rc::Rc;
    use windows::Win32::Foundation::HWND;

    pub struct AppUi {
        inner: Rc<App>,
        event_handler: RefCell<Option<EventHandler>>,
        raw_event_handler: RefCell<Option<RawEventHandler>>,
    }

    impl NativeUi<AppUi> for App {
        fn build_ui(mut app: App) -> Result<AppUi, NwgError> {
            use native_windows_gui::Event as E;

            /* Controls */

            MessageWindow::builder().build(&mut app.window)?;

            TrayNotification::builder()
                .parent(&app.window)
                .icon(Icon::from_file("res/app.ico", true).ok().as_ref())
                // .icon(Some(&r_icon!(IDI_APP_ICON)))
                // .tip(Some(rs!(IDS_KEEPING_AUDIO_DEVICE_AWAKE)))
                .build(&mut app.tray)?;

            Menu::builder()
                .popup(true)
                .parent(&app.window)
                .build(&mut app.tray_menu)?;

            MenuItem::builder()
                // .text(rs!(IDS_EXIT))
                .text("Exit")
                .parent(&app.tray_menu)
                .build(&mut app.exit_menu_item)?;

            /* Wrap-up */

            let ui = AppUi {
                inner: Rc::new(app),
                event_handler: Default::default(),
                raw_event_handler: Default::default(),
            };

            /* Events */

            let app_rc = Rc::downgrade(&ui.inner);
            let handle_events = move |evt, _evt_data, handle| {
                if let Some(app) = app_rc.upgrade() {
                    match evt {
                        E::OnInit => {
                            if &handle == &app.window {
                                app.on_app_init();
                            }
                        }
                        E::OnContextMenu => {
                            if &handle == &app.tray {
                                app.on_show_menu();
                            }
                        }
                        E::OnMenuItemSelected => {
                            if &handle == &app.exit_menu_item {
                                app.on_app_exit();
                            }
                        }
                        _ => {}
                    }
                }
            };

            *ui.event_handler.borrow_mut() =
                Some(full_bind_event_handler(&ui.window.handle, handle_events));

            /* Raw event handler */

            let app_rc = Rc::downgrade(&ui.inner);
            let raw_event_handler = move |handle, msg, w_param, l_param| {
                if let Some(app) = app_rc.upgrade() {
                    handle_raw_input_event(HWND(handle as *mut _), msg, w_param, l_param);
                }
                None
            };

            *ui.raw_event_handler.borrow_mut() = Some(
                bind_raw_event_handler(&ui.window.handle, 0x280471, raw_event_handler)
                    .expect("Failed to bind raw event handler"),
            );

            Ok(ui)
        }
    }

    impl Drop for AppUi {
        fn drop(&mut self) {
            let event_handler = self.event_handler.borrow();
            if event_handler.is_some() {
                unbind_event_handler(event_handler.as_ref().unwrap());
            }

            let raw_event_handler = self.raw_event_handler.borrow();
            if raw_event_handler.is_some() {
                unbind_raw_event_handler(raw_event_handler.as_ref().unwrap()).unwrap();
            }
        }
    }

    impl Deref for AppUi {
        type Target = App;

        fn deref(&self) -> &App {
            &self.inner
        }
    }
}
