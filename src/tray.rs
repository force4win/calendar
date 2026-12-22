use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::{
    Foundation::HWND,
    UI::{Shell::*, WindowsAndMessaging::*},
};

const CALLBACK: u32 = WM_APP + 145;
const ID: usize = 145;

pub fn install(cc: &eframe::CreationContext<'_>) {
    let Ok(handle) = cc.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return;
    };
    let restart: Vec<_> = "TaskbarCreated\0".encode_utf16().collect();
    unsafe {
        let message = RegisterWindowMessageW(restart.as_ptr());
        SetWindowSubclass(handle.hwnd.get(), Some(dispatch), ID, message as usize);
    }
}

fn icon_data(hwnd: HWND) -> NOTIFYICONDATAW {
    // The shell expects all unused fields to be zero.
    let mut data: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    data.cbSize = std::mem::size_of_val(&data) as u32;
    data.hWnd = hwnd;
    data.uID = ID as u32;
    data
}

unsafe fn add_icon(hwnd: HWND) -> bool {
    let mut data = icon_data(hwnd);
    data.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    data.uCallbackMessage = CALLBACK;
    // Borrow the window icon that eframe created from Ficha's embedded PNG.
    data.hIcon = unsafe { SendMessageW(hwnd, WM_GETICON, ICON_BIG as usize, 0) };
    if data.hIcon == 0 {
        return false;
    }
    for (dst, src) in data
        .szTip
        .iter_mut()
        .zip("Ficha · Abrir agenda".encode_utf16())
    {
        *dst = src;
    }
    unsafe { Shell_NotifyIconW(NIM_ADD, &data) != 0 }
}

unsafe extern "system" fn dispatch(
    hwnd: HWND,
    msg: u32,
    w: usize,
    l: isize,
    _: usize,
    restart: usize,
) -> isize {
    unsafe {
        match msg {
            WM_SIZE if w == SIZE_MINIMIZED as usize => {
                let result = DefSubclassProc(hwnd, msg, w, l);
                if add_icon(hwnd) {
                    ShowWindow(hwnd, SW_HIDE);
                }
                return result;
            }
            CALLBACK if l as u32 == WM_LBUTTONUP => {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
                return 0;
            }
            WM_SIZE if w != SIZE_MINIMIZED as usize => {
                Shell_NotifyIconW(NIM_DELETE, &icon_data(hwnd));
            }
            WM_NCDESTROY => {
                Shell_NotifyIconW(NIM_DELETE, &icon_data(hwnd));
                RemoveWindowSubclass(hwnd, Some(dispatch), ID);
            }
            _ if restart != 0 && msg as usize == restart && IsWindowVisible(hwnd) == 0 => {
                if !add_icon(hwnd) {
                    ShowWindow(hwnd, SW_RESTORE);
                }
            }
            _ => {}
        }
        DefSubclassProc(hwnd, msg, w, l)
    }
}
