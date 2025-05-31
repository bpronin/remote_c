/*

Cargo.toml

[dependencies]
windows = { version = "0.61.1", features = [
"Win32",
"Win32_System",
"Win32_System_LibraryLoader",
"Win32_UI",
"Win32_UI_Input",
"Win32_UI_WindowsAndMessaging",
"Win32_Graphics_Gdi"] }

*/

use std::mem::{size_of, zeroed};
use std::ptr::null_mut;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::*;
use windows::Win32::UI::WindowsAndMessaging::WNDCLASSW;
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn main() -> Result<()> {
    unsafe {
        let h_instance = HINSTANCE::from(GetModuleHandleW(None)?);

        let class_name = pcw_str("RawInputWindow");

        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: h_instance,
            lpszClassName: class_name,
            ..zeroed()
        });

        let hwnd = CreateWindowExW(
            Default::default(),
            class_name,
            PCWSTR::null(),
            WS_OVERLAPPEDWINDOW,
            0,
            0,
            100,
            100,
            None,
            None,
            Some(h_instance),
            Some(null_mut()),
        )?;

        register_raw_input_devices(hwnd)?;

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, Some(HWND(null_mut())), 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        Ok(())
    }
}

fn pcw_str(s: &str) -> PCWSTR {
    PCWSTR(
        (s.to_string() + "\0")
            .encode_utf16()
            .collect::<Vec<_>>()
            .as_ptr(),
    )
}

fn register_raw_input_devices(handle: HWND) -> Result<()> {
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

extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_INPUT => {
                if let Some(input) = get_raw_input(l_param) {
                    if input.header.dwType == RIM_TYPEHID.0 {
                        println!("RAWINPUT: Message = {:#04X}", input.data.keyboard.Message);
                    }
                }
            }
            WM_DESTROY => {
                PostQuitMessage(0);
            }
            _ => {}
        }

        DefWindowProcW(hwnd, msg, w_param, l_param)
    }
}
