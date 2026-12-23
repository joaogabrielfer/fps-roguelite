//! The few orders to the graphics card that raylib doesn't have: a picture with several samples in every dot, so edges
//! are smooth without working out every surface several times.

use raylib::ffi;
use std::ffi::{CStr, c_char, c_void};

unsafe extern "C" {
    /// raylib opens its window with GLFW, which is built into it.
    fn glfwGetProcAddress(name: *const c_char) -> *const c_void;
}
/// None if the driver doesn't know it.
pub fn order(name: &CStr) -> Option<*const c_void> {
    let f = unsafe { glfwGetProcAddress(name.as_ptr()) };
    (!f.is_null()).then_some(f)
}
macro_rules! orders {
    ($($name:ident = $real:literal ($($t:ty),*);)*) => {
        struct Orders { $($name: unsafe extern "system" fn($($t),*),)* }
        impl Orders {
            fn load() -> Option<Orders> {
                Some(Orders { $($name: unsafe { std::mem::transmute::<*const c_void, unsafe extern "system" fn($($t),*)>(order($real)?) },)* })
            }
        }
    };
}
orders! {
    gen_buffers = c"glGenRenderbuffers" (i32, *mut u32);
    bind_buffer = c"glBindRenderbuffer" (u32, u32);
    store = c"glRenderbufferStorageMultisample" (u32, i32, u32, i32, i32);
    attach = c"glFramebufferRenderbuffer" (u32, u32, u32, u32);
    delete_buffers = c"glDeleteRenderbuffers" (i32, *const u32);
    bind_frame = c"glBindFramebuffer" (u32, u32);
    blit = c"glBlitFramebuffer" (i32, i32, i32, i32, i32, i32, i32, i32, u32, u32);
    bind_texture = c"glBindTexture" (u32, u32);
    image = c"glTexImage2D" (u32, i32, i32, i32, i32, i32, u32, u32, *const c_void);
    parameter = c"glTexParameteri" (u32, u32, i32);
    ask = c"glGetIntegerv" (u32, *mut i32);
}

/// A depth picture in a format that is sure to be the same as the one with several samples.
pub fn depth(w: i32, h: i32) -> Option<u32> {
    let o = Orders::load()?;
    unsafe {
        let id = ffi::rlLoadTextureDepth(w, h, false);
        (o.bind_texture)(0x0DE1, id);
        (o.image)(0x0DE1, 0, 0x81A6, w, h, 0, 0x1902, 0x1405, std::ptr::null());
        for (what, v) in [(0x2801, 0x2600), (0x2800, 0x2600), (0x2802, 0x812F), (0x2803, 0x812F)] {
            (o.parameter)(0x0DE1, what, v);
        }
        (o.bind_texture)(0x0DE1, 0);
        Some(id)
    }
}

/// Draw here, and then `settle` it onto an ordinary picture.
pub struct Smooth {
    orders: Orders,
    frame: u32,
    parts: [u32; 2],
    w: i32,
    h: i32,
}
impl Smooth {
    pub fn new(w: i32, h: i32, samples: i32) -> Option<Smooth> {
        let o = Orders::load()?;
        unsafe {
            let mut most = 0;
            (o.ask)(0x8D57, &mut most);
            let samples = samples.min(most);
            if samples < 2 {
                return None;
            }
            let frame = ffi::rlLoadFramebuffer();
            let mut parts = [0; 2];
            (o.gen_buffers)(2, parts.as_mut_ptr());
            for (id, format) in parts.iter().zip([0x8058, 0x81A6]) {
                (o.bind_buffer)(0x8D41, *id);
                (o.store)(0x8D41, samples, format, w, h);
            }
            (o.bind_buffer)(0x8D41, 0);
            (o.bind_frame)(0x8D40, frame);
            (o.attach)(0x8D40, 0x8CE0, 0x8D41, parts[0]);
            (o.attach)(0x8D40, 0x8D00, 0x8D41, parts[1]);
            (o.bind_frame)(0x8D40, 0);
            let s = Smooth { orders: o, frame, parts, w, h };
            ffi::rlFramebufferComplete(frame).then_some(s)
        }
    }
    /// The same as `t`, but what is drawn on it gets smooth edges.
    pub fn over(&self, t: ffi::RenderTexture2D) -> ffi::RenderTexture2D {
        ffi::RenderTexture2D { id: self.frame, ..t }
    }
    /// Puts what was drawn onto the ordinary picture.
    pub fn settle(&self, to: &ffi::RenderTexture2D) {
        let (o, w, h) = (&self.orders, self.w, self.h);
        unsafe {
            (o.bind_frame)(0x8CA8, self.frame);
            (o.bind_frame)(0x8CA9, to.id);
            for what in [0x4000, 0x100] {
                (o.blit)(0, 0, w, h, 0, 0, w, h, what, 0x2600);
            }
            (o.bind_frame)(0x8D40, 0);
        }
    }
}
impl Drop for Smooth {
    fn drop(&mut self) {
        unsafe {
            (self.orders.bind_frame)(0x8D40, 0);
            ffi::rlUnloadFramebuffer(self.frame);
            (self.orders.delete_buffers)(2, self.parts.as_ptr());
        }
    }
}
