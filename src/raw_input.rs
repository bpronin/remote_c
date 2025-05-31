use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::Input::{
    GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE, RAWINPUTHEADER, RAWINPUT_0,
    RIDEV_INPUTSINK, RID_INPUT, RIM_TYPEHID,
};
use windows::Win32::UI::WindowsAndMessaging::WM_INPUT;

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

pub fn get_raw_input(l_param: LPARAM) -> Option<RAWINPUT> {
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

pub fn get_raw_hid_input(msg: u32, l_param: LPARAM) -> Option<RAWINPUT_0> {
    if msg == WM_INPUT {
        if let Some(input) = get_raw_input(l_param) {
            if input.header.dwType == RIM_TYPEHID.0 {
                return Some(input.data);
            }
        }
    }
    None
}
