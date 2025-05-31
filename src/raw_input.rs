use std::cell::RefCell;
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP,
    VIRTUAL_KEY, VK_BACK, VK_DOWN, VK_ESCAPE, VK_LEFT, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PREV_TRACK,
    VK_RETURN, VK_RIGHT, VK_UP,
};
use windows::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER,
    RIDEV_INPUTSINK, RID_INPUT, RIM_TYPEHID,
};
use windows::Win32::UI::WindowsAndMessaging::{
    KillTimer, SetTimer, SystemParametersInfoW, SPI_GETKEYBOARDDELAY,
    SPI_GETKEYBOARDSPEED, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, WM_INPUT, WM_TIMER,
};

thread_local! {
    static LAST_RAW_MESSAGE: RefCell<u32> = RefCell::new(Default::default());
}

const INIT_TIMER_ID: usize = 1;
const REPEAT_TIMER_ID: usize = 2;

pub fn handle_raw_input_event(hwnd: HWND, msg: u32, w_param: usize, l_param: isize) {
    match msg {
        WM_INPUT => {
            if let Some(input) = get_raw_input(LPARAM(l_param)) {
                if input.header.dwType == RIM_TYPEHID.0 {
                    let raw_message = unsafe { input.data.keyboard.Message };
                    if raw_message != 0x02 {
                        process_message(raw_message, false);
                        LAST_RAW_MESSAGE.replace(raw_message);
                        start_init_timer(hwnd);
                    } else {
                        stop_timers(hwnd);
                        process_message(LAST_RAW_MESSAGE.take(), true);
                    }
                }
            }
        }
        WM_TIMER => match w_param {
            INIT_TIMER_ID => start_repeat_timer(hwnd),
            REPEAT_TIMER_ID => LAST_RAW_MESSAGE.with_borrow(|raw_message| {
                process_message(*raw_message, false);
            }),
            _ => {}
        },
        _ => {}
    }
}

fn start_init_timer(hwnd: HWND) {
    let settings = get_keyboard_repeat_settings().unwrap();
    unsafe {
        SetTimer(Some(hwnd), INIT_TIMER_ID, settings.0, None);
    }
}

fn start_repeat_timer(hwnd: HWND) {
    let settings = get_keyboard_repeat_settings().unwrap();
    unsafe {
        SetTimer(Some(hwnd), REPEAT_TIMER_ID, settings.1, None);
    }
}

fn stop_timers(hwnd: HWND) {
    unsafe {
        KillTimer(Some(hwnd), INIT_TIMER_ID).unwrap();
        KillTimer(Some(hwnd), REPEAT_TIMER_ID).unwrap();
    }
}

fn process_message(message: u32, is_up: bool) {
    match message {
        0x4102 => send_input(VK_RETURN, is_up),
        0x4202 => send_input(VK_UP, is_up),
        0x4302 => send_input(VK_DOWN, is_up),
        0x4402 => send_input(VK_LEFT, is_up),
        0x4502 => send_input(VK_RIGHT, is_up),
        0x22402 => send_input(VK_ESCAPE, is_up),
        0x26A02 => send_input(VK_BACK, is_up),
        0x8302 => send_input(VK_MEDIA_PREV_TRACK, is_up),
        0x8402 => send_input(VK_MEDIA_NEXT_TRACK, is_up),
        _ => {}
    }
}

fn send_input(key: VIRTUAL_KEY, is_up: bool) {
    let mut flags = KEYBD_EVENT_FLAGS::default();
    if is_up {
        flags |= KEYEVENTF_KEYUP;
    }

    let input = INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                dwFlags: flags,
                ..Default::default()
            },
        },
    };

    unsafe { SendInput(&[input], size_of::<INPUT>() as i32) };
}

pub fn register_raw_input_devices(handle: HWND) -> windows::core::Result<()> {
    let devices = [RAWINPUTDEVICE {
        usUsagePage: 0x0C,
        usUsage: 0x01,
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: handle,
    }];

    unsafe { RegisterRawInputDevices(&devices, size_of::<RAWINPUTDEVICE>() as u32)? }

    Ok(())
}

fn get_raw_input(l_param: LPARAM) -> Option<RAWINPUT> {
    unsafe {
        let mut buffer_size = 0u32;

        GetRawInputData(
            HRAWINPUT(l_param.0 as *mut _),
            RID_INPUT,
            None,
            &mut buffer_size,
            size_of::<RAWINPUTHEADER>() as u32,
        );

        let mut buffer = vec![0u8; buffer_size as usize];

        if GetRawInputData(
            HRAWINPUT(l_param.0 as *mut _),
            RID_INPUT,
            Some(buffer.as_mut_ptr() as *mut _),
            &mut buffer_size,
            size_of::<RAWINPUTHEADER>() as u32,
        ) == buffer_size
        {
            return Some(*(buffer.as_ptr() as *const RAWINPUT));
        }
        None
    }
}

/// Возвращает (delay_ms, repeat_interval_ms)
/// - delay_ms: задержка перед началом повтора (в миллисекундах)
/// - repeat_interval_ms: интервал между повторами (в миллисекундах)
pub fn get_keyboard_repeat_settings() -> Option<(u32, u32)> {
    unsafe {
        let mut speed: u32 = 0;
        let mut delay: u32 = 0;

        let ok_speed = SystemParametersInfoW(
            SPI_GETKEYBOARDSPEED,
            0,
            Some(&mut speed as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );

        let ok_delay = SystemParametersInfoW(
            SPI_GETKEYBOARDDELAY,
            0,
            Some(&mut delay as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );

        if ok_speed.is_ok() && ok_delay.is_ok() {
            // delay: 0 = 250ms, 1 = 500ms, 2 = 750ms, 3 = 1000ms
            let delay_ms = 250 + delay * 250;
            // speed: 0 = ~400ms, 31 = ~33ms (обратно пропорционально)
            let repeat_interval_ms = 400u32.saturating_sub(speed * 12);
            Some((delay_ms, repeat_interval_ms))
        } else {
            None
        }
    }
}
