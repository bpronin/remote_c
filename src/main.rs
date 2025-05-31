mod raw_input;
mod ui;
mod util;

fn main() -> Result<(), String> {
    ui::run_main()?;
    Ok(())
}

//
// extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w_param: WPARAM, l_param: LPARAM) -> LRESULT {
//     unsafe {
//         if let Some(data) = get_raw_hid_input(msg, l_param) {
//             println!("RAWINPUT: Message = {:#04X}", data.keyboard.Message);
//         }
//
//         match msg {
//             WM_DESTROY => {
//                 PostQuitMessage(0);
//             }
//             _ => {}
//         }
//
//         DefWindowProcW(hwnd, msg, w_param, l_param)
//     }
// }
