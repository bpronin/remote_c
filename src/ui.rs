use crate::raw_input::RwInputHandler;
use crate::res::RESOURCES;
use crate::res_ids::{IDI_ICON_APP, IDS_APP_TITLE, IDS_EXIT};
use crate::{r_icon, rs};
use native_windows_gui::{
    bind_raw_event_handler, dispatch_thread_events, full_bind_event_handler, stop_thread_dispatch, unbind_event_handler, unbind_raw_event_handler, Event, EventHandler,
    GlobalCursor, Menu, MenuItem, MessageWindow,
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
    default_event_handler: RefCell<Option<EventHandler>>,
    raw_event_handler: RefCell<Option<RawEventHandler>>,
}

impl NativeUi<AppUi> for App {
    fn build_ui(mut app: App) -> Result<AppUi, NwgError> {
        /* Controls */

        MessageWindow::builder().build(&mut app.window)?; /* hidden main window */

        TrayNotification::builder()
            .parent(&app.window)
            .icon(Some(&r_icon!(IDI_ICON_APP)))
            .tip(Some(rs!(IDS_APP_TITLE)))
            .build(&mut app.tray)?;

        Menu::builder()
            .popup(true)
            .parent(&app.window)
            .build(&mut app.tray_menu)?;

        MenuItem::builder()
            .text(rs!(IDS_EXIT))
            .parent(&app.tray_menu)
            .build(&mut app.exit_menu_item)?;

        /* Wrap-up */

        let ui = AppUi {
            app: Rc::new(app),
            default_event_handler: Default::default(),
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

        /* Setup default event handler */

        *ui.default_event_handler.borrow_mut() = Some(full_bind_event_handler(
            &ui.app.window.handle,
            handle_events,
        ));

        /* Setup raw event handler */

        let app_ptr = Rc::downgrade(&ui.app);
        let raw_event_handler = move |_handle, msg, w_param, l_param| {
            if let Some(app) = app_ptr.upgrade() {
                app.on_raw_input(msg, w_param, l_param);
            }
            None
        };

        const RAW_HANDLER_ID: usize = 0x280471; /* random number */
        *ui.raw_event_handler.borrow_mut() = Some(
            bind_raw_event_handler(&ui.app.window.handle, RAW_HANDLER_ID, raw_event_handler)
                .expect("Failed to bind raw event handler"),
        );

        Ok(ui)
    }
}

impl Drop for AppUi {
    fn drop(&mut self) {
        if let Some(handler) = self.default_event_handler.borrow().as_ref() {
            unbind_event_handler(handler);
        }

        if let Some(handler) = self.raw_event_handler.borrow().as_ref() {
            unbind_raw_event_handler(handler).unwrap();
        }
    }
}
