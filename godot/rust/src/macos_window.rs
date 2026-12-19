//! Controls macOS application presentation chrome (`Dock` and menu bar) during
//! borderless fullscreen so edge-panning at screen borders does not reveal OS UI.

#[cfg(target_os = "macos")]
mod imp {
    use std::ffi::{c_char, c_void};
    use std::mem::transmute;

    const NS_APP_PRESENTATION_DEFAULT: usize = 0;
    const NS_APP_PRESENTATION_HIDE_DOCK: usize = 1 << 1;
    const NS_APP_PRESENTATION_HIDE_MENU_BAR: usize = 1 << 3;

    #[link(name = "objc")]
    extern "C" {
        fn objc_getClass(name: *const c_char) -> *mut c_void;
        fn sel_registerName(name: *const c_char) -> *mut c_void;
        fn objc_msgSend();
    }

    #[link(name = "AppKit", kind = "framework")]
    extern "C" {}

    unsafe fn shared_app() -> *mut c_void {
        let cls = objc_getClass(b"NSApplication\0".as_ptr().cast::<c_char>());
        if cls.is_null() {
            return std::ptr::null_mut();
        }
        let sel = sel_registerName(b"sharedApplication\0".as_ptr().cast::<c_char>());
        let msg: unsafe extern "C" fn(*mut c_void, *mut c_void) -> *mut c_void =
            transmute(objc_msgSend as *const c_void);
        msg(cls, sel)
    }

    pub fn set_kiosk_chrome_hidden(hidden: bool) -> bool {
        unsafe {
            let app = shared_app();
            if app.is_null() {
                return false;
            }
            let opts = if hidden {
                NS_APP_PRESENTATION_HIDE_DOCK | NS_APP_PRESENTATION_HIDE_MENU_BAR
            } else {
                NS_APP_PRESENTATION_DEFAULT
            };
            let sel = sel_registerName(b"setPresentationOptions:\0".as_ptr().cast::<c_char>());
            let msg: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) =
                transmute(objc_msgSend as *const c_void);
            msg(app, sel, opts);
            true
        }
    }

    pub fn presentation_options() -> u64 {
        unsafe {
            let app = shared_app();
            if app.is_null() {
                return 0;
            }
            let sel = sel_registerName(b"presentationOptions\0".as_ptr().cast::<c_char>());
            let msg: unsafe extern "C" fn(*mut c_void, *mut c_void) -> usize =
                transmute(objc_msgSend as *const c_void);
            msg(app, sel) as u64
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    pub fn set_kiosk_chrome_hidden(_hidden: bool) -> bool {
        false
    }

    pub fn presentation_options() -> u64 {
        0
    }
}

/// Hides or restores the macOS Dock and menu bar while keeping Cmd+Tab switching enabled.
pub fn set_kiosk_chrome_hidden(hidden: bool) -> bool {
    imp::set_kiosk_chrome_hidden(hidden)
}

/// Returns the active macOS `NSApplication.presentationOptions` bitmask (0 off macOS).
pub fn presentation_options() -> u64 {
    imp::presentation_options()
}
