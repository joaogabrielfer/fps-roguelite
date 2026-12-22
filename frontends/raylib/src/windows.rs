//! Windows only. The game has no console of its own, so messages need somewhere to go.

use std::ffi::c_void;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn AttachConsole(process: u32) -> i32;
    fn GetConsoleWindow() -> *mut c_void;
}
#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(owner: *mut c_void, text: *const u16, title: *const u16, kind: u32) -> i32;
}

/// Started from a terminal, the game prints there.
pub fn use_terminal() {
    const PARENT: u32 = u32::MAX;
    unsafe { AttachConsole(PARENT) };
}

/// Started with a double click, an error is shown in a box. Otherwise the game would just not open.
pub fn show_error(e: &str) {
    if !unsafe { GetConsoleWindow() }.is_null() {
        return;
    }
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    const ERROR_ICON: u32 = 0x10;
    unsafe { MessageBoxW(std::ptr::null_mut(), wide(e).as_ptr(), wide("The game couldn't start").as_ptr(), ERROR_ICON) };
}
