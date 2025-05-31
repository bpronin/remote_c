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
        let class_name = "RawInputWindow\0".encode_utf16().collect::<Vec<_>>();
        let h_instance = HINSTANCE::from(GetModuleHandleW(None)?);

        let wnd_class = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: h_instance,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            ..zeroed()
        };

        RegisterClassW(&wnd_class);

        let hwnd = CreateWindowExW(
            Default::default(),
            PCWSTR(class_name.as_ptr()),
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
        );

        let rid = RAWINPUTDEVICE {
            usUsagePage: 0x0C,
            usUsage: 0x01,
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd.clone()?,
        };
        RegisterRawInputDevices(&[rid], size_of::<RAWINPUTDEVICE>() as u32)?;

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, Some(HWND(null_mut())), 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        Ok(())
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
