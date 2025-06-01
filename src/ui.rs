use crate::raw_input::RwInputHandler;
use native_windows_gui::{
    bind_raw_event_handler, dispatch_thread_events, full_bind_event_handler, stop_thread_dispatch, unbind_event_handler, unbind_raw_event_handler, Event, EventHandler, GlobalCursor,
    Icon, Menu, MenuItem, MessageWindow,
    NativeUi, NwgError, RawEventHandler, TrayNotification,
};
use std::cell::RefCell;
use std::rc::Rc;
use windows::Win32::Foundation::HWND;

#[derive(Default)]
pub struct App {
    raw_input_handler: RwInputHandler,
    window: MessageWindow,
    tray: TrayNotification,
    tray_menu: Menu,
    exit_menu_item: MenuItem,
}

impl App {
    pub(crate) fn run() {
        let _ui = Self::build_ui(Self::default()).expect("Failed to build UI");
        dispatch_thread_events();
    }

    fn hwnd(&self) -> HWND {
        HWND(self.window.handle.hwnd().unwrap() as _)
    }

    fn on_app_init(&self) {
        self.raw_input_handler.init(self.hwnd());
    }

    fn on_raw_input(&self, msg: u32, w_param: usize, l_param: isize) {
        self.raw_input_handler
            .handle_event(self.hwnd(), msg, w_param, l_param);
    }

    fn on_app_exit(&self) {
        stop_thread_dispatch();
    }

    fn on_show_menu(&self) {
        let (x, y) = GlobalCursor::position();
        self.tray_menu.popup(x, y);
    }
}

pub struct AppUi {
    app: Rc<App>,
    event_handler: RefCell<Option<EventHandler>>,
    raw_event_handler: RefCell<Option<RawEventHandler>>,
}

impl NativeUi<AppUi> for App {
    fn build_ui(mut app: App) -> Result<AppUi, NwgError> {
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
            app: Rc::new(app),
            event_handler: Default::default(),
            raw_event_handler: Default::default(),
        };

        /* Events */

        let app_ptr = Rc::downgrade(&ui.app);
        let handle_events = move |evt, _evt_data, handle| {
            if let Some(app) = app_ptr.upgrade() {
                match evt {
                    Event::OnInit => {
                        if &handle == &app.window {
                            app.on_app_init();
                        }
                    }
                    Event::OnContextMenu => {
                        if &handle == &app.tray {
                            app.on_show_menu();
                        }
                    }
                    Event::OnMenuItemSelected => {
                        if &handle == &app.exit_menu_item {
                            app.on_app_exit();
                        }
                    }
                    _ => {}
                }
            }
        };

        *ui.event_handler.borrow_mut() = Some(full_bind_event_handler(
            &ui.app.window.handle,
            handle_events,
        ));

        /* Raw event handler */

        let app_ptr = Rc::downgrade(&ui.app);
        let raw_event_handler = move |_handle, msg, w_param, l_param| {
            if let Some(app) = app_ptr.upgrade() {
                app.on_raw_input(msg, w_param, l_param);
            }
            None
        };

        *ui.raw_event_handler.borrow_mut() = Some(
            bind_raw_event_handler(&ui.app.window.handle, 0x280471, raw_event_handler)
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
