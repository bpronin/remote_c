use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBD_EVENT_FLAGS, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput,
    VIRTUAL_KEY, VK_BACK, VK_DOWN, VK_ESCAPE, VK_LEFT, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PREV_TRACK,
    VK_RETURN, VK_RIGHT, VK_UP,
};
use windows::Win32::UI::Input::{
    GetRawInputData, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RID_INPUT,
    RIDEV_INPUTSINK, RIM_TYPEHID, RegisterRawInputDevices,
};
use windows::Win32::UI::WindowsAndMessaging::{
    KillTimer, SPI_GETKEYBOARDDELAY, SPI_GETKEYBOARDSPEED, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    SetTimer, SystemParametersInfoW, WM_INPUT, WM_TIMER,
};

const INIT_TIMER_ID: usize = 1;
const REPEAT_TIMER_ID: usize = 2;

pub fn register_raw_input_devices(hwnd: HWND) {
    let devices = [RAWINPUTDEVICE {
        usUsagePage: 0x0C,
        usUsage: 0x01,
        dwFlags: RIDEV_INPUTSINK,
        hwndTarget: hwnd,
    }];

    unsafe {
        RegisterRawInputDevices(&devices, size_of::<RAWINPUTDEVICE>() as u32)
            .expect("Failed to register raw input devices");
    }
}

pub fn handle_raw_input_message(
    window: HWND,
    msg: u32,
    w_param: WPARAM,
    l_param: LPARAM,
    last_msg: &mut u32,
) -> bool {
    match msg {
        WM_INPUT => {
            if let Some(input) = get_raw_input(l_param) {
                if input.header.dwType == RIM_TYPEHID.0 {
                    let raw_message = unsafe { input.data.keyboard.Message };
                    if raw_message != 0x02 {
                        process_raw_message(raw_message, false);
                        *last_msg = raw_message;
                        start_init_timer(window);
                    } else {
                        stop_timers(window);
                        process_raw_message(*last_msg, true);
                    }
                }
            }

            true
        }
        WM_TIMER => match w_param.0 {
            INIT_TIMER_ID => {
                start_repeat_timer(window);

                true
            }
            REPEAT_TIMER_ID => {
                process_raw_message(*last_msg, false);

                true
            }
            _ => false,
        },
        _ => false,
    }
}

fn process_raw_message(message: u32, is_up: bool) {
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

fn start_init_timer(hwnd: HWND) {
    if let Some(delay) = get_keyboard_repeat_delay() {
        unsafe {
            SetTimer(Some(hwnd), INIT_TIMER_ID, delay, None);
        }
    }
}

fn start_repeat_timer(hwnd: HWND) {
    if let Some(interval) = get_keyboard_repeat_interval() {
        unsafe {
            SetTimer(Some(hwnd), REPEAT_TIMER_ID, interval, None);
        }
    }
}

fn stop_timers(hwnd: HWND) {
    unsafe {
        let _ = KillTimer(Some(hwnd), INIT_TIMER_ID);
        let _ = KillTimer(Some(hwnd), REPEAT_TIMER_ID);
    }
}

fn get_keyboard_repeat_interval() -> Option<u32> {
    unsafe {
        let mut interval = 0u32;

        if SystemParametersInfoW(
            SPI_GETKEYBOARDSPEED,
            0,
            Some(&mut interval as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
        {
            Some(400u32.saturating_sub(interval * 12))
        } else {
            None
        }
    }
}

fn get_keyboard_repeat_delay() -> Option<u32> {
    unsafe {
        let mut delay = 0u32;

        if SystemParametersInfoW(
            SPI_GETKEYBOARDDELAY,
            0,
            Some(&mut delay as *mut _ as *mut _),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
        .is_ok()
        {
            Some(250 + delay * 250)
        } else {
            None
        }
    }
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
