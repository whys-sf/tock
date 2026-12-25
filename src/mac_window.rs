//! macOS window buttons ("traffic lights") placement.
//!
//! The window uses an integrated title bar, so AppKit keeps its three window buttons at a
//! fixed spot in the window's top-left corner. When the interface draws floating islands,
//! that corner belongs to the backdrop, so the buttons are moved by the island inset to sit
//! inside the leftmost island (the way Winc does it) instead of docking the island to the
//! window corner. The original positions are remembered per window, so an offset of zero
//! puts the buttons back exactly where AppKit had them.
//!
//! Called every frame of the main window on the main thread; the work is a handful of
//! Objective-C messages, and frames are only written when they actually differ.

use std::collections::HashMap;
use std::ffi::CStr;
use std::sync::Mutex;

use objc2::class;
use objc2::encode::{Encode, Encoding};
use objc2::msg_send;
use objc2::runtime::AnyObject;

/// `NSWindowButton`: close, minimize and zoom.
const BUTTONS: [usize; 3] = [0, 1, 2];
/// `NSWindowStyleMaskTitled`.
const TITLED: usize = 1 << 0;
/// `NSWindowStyleMaskFullScreen`.
const FULL_SCREEN: usize = 1 << 14;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CGPoint {
    pub x: f64,
    pub y: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct CGSize {
    pub w: f64,
    pub h: f64,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct CGRect {
    pub origin: CGPoint,
    pub size: CGSize,
}

// SAFETY: matches CoreGraphics' 64-bit `CGPoint`, `CGSize` and `CGRect`: doubles in this order.
unsafe impl Encode for CGPoint {
    const ENCODING: Encoding = Encoding::Struct("CGPoint", &[Encoding::Double, Encoding::Double]);
}

// SAFETY: as above.
unsafe impl Encode for CGSize {
    const ENCODING: Encoding = Encoding::Struct("CGSize", &[Encoding::Double, Encoding::Double]);
}

// SAFETY: as above.
unsafe impl Encode for CGRect {
    const ENCODING: Encoding = Encoding::Struct("CGRect", &[CGPoint::ENCODING, CGSize::ENCODING]);
}

/// Where AppKit put each button of a window, by window address.
static BASE: Mutex<Option<HashMap<usize, [CGPoint; 3]>>> = Mutex::new(None);

/// Moves the window buttons of the main window right by `dx` and down by `dy` logical
/// pixels from where AppKit placed them. Zero offsets restore the original positions.
pub fn place_window_buttons(dx: f32, dy: f32) {
    let debug = std::env::var_os("TOCK_DEBUG_BUTTONS").is_some();
    let Ok(mut guard) = BASE.lock() else {
        return;
    };
    let base = guard.get_or_insert_with(HashMap::new);
    // SAFETY: public AppKit methods, called on the main thread while a frame is drawn; every
    // object is null-checked before it is messaged.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if app.is_null() {
            return;
        }
        let windows: *mut AnyObject = msg_send![app, windows];
        if windows.is_null() {
            return;
        }
        let count: usize = msg_send![windows, count];
        for index in 0..count {
            let window: *mut AnyObject = msg_send![windows, objectAtIndex: index];
            if window.is_null() || !is_main_window(window) {
                continue;
            }
            let mask: usize = msg_send![window, styleMask];
            if mask & TITLED == 0 || mask & FULL_SCREEN != 0 {
                continue;
            }
            let entry = base.entry(window as usize).or_insert_with(|| {
                let mut origins = [CGPoint::default(); 3];
                for (kind, origin) in BUTTONS.iter().zip(origins.iter_mut()) {
                    let button: *mut AnyObject = msg_send![window, standardWindowButton: *kind];
                    if button.is_null() {
                        continue;
                    }
                    let frame: CGRect = msg_send![button, frame];
                    *origin = frame.origin;
                }
                if debug {
                    eprintln!("tock: window buttons at {origins:?}");
                }
                origins
            });
            for (kind, origin) in BUTTONS.iter().zip(entry.iter()) {
                let button: *mut AnyObject = msg_send![window, standardWindowButton: *kind];
                if button.is_null() {
                    continue;
                }
                let hidden: bool = msg_send![button, isHidden];
                if hidden {
                    continue;
                }
                let wanted = CGPoint {
                    x: origin.x + dx as f64,
                    // The button's superview is flipped: y grows upwards.
                    y: origin.y - dy as f64,
                };
                let frame: CGRect = msg_send![button, frame];
                if (frame.origin.x - wanted.x).abs() > 0.01
                    || (frame.origin.y - wanted.y).abs() > 0.01
                {
                    let _: () = msg_send![button, setFrameOrigin: wanted];
                }
            }
        }
    }
}

/// The right edge of the rightmost window button of the main window, in logical pixels from
/// the window's left edge. CPUI measures the title bar the same way; reading the buttons
/// directly after `place_window_buttons` keeps a control placed beside them anchored to where
/// they are now, even on the frame their inset changes.
pub fn titlebar_buttons_right() -> Option<f32> {
    // SAFETY: public AppKit methods, called on the main thread while a frame is drawn; every
    // object is null-checked before it is messaged.
    unsafe {
        let app: *mut AnyObject = msg_send![class!(NSApplication), sharedApplication];
        if app.is_null() {
            return None;
        }
        let windows: *mut AnyObject = msg_send![app, windows];
        if windows.is_null() {
            return None;
        }
        let count: usize = msg_send![windows, count];
        for index in 0..count {
            let window: *mut AnyObject = msg_send![windows, objectAtIndex: index];
            if window.is_null() || !is_main_window(window) {
                continue;
            }
            let mask: usize = msg_send![window, styleMask];
            if mask & TITLED == 0 || mask & FULL_SCREEN != 0 {
                continue;
            }
            let mut right = f32::NEG_INFINITY;
            for kind in BUTTONS {
                let button: *mut AnyObject = msg_send![window, standardWindowButton: kind];
                if button.is_null() {
                    continue;
                }
                let hidden: bool = msg_send![button, isHidden];
                if hidden {
                    continue;
                }
                let frame: CGRect = msg_send![button, frame];
                right = right.max((frame.origin.x + frame.size.w) as f32);
            }
            if right.is_finite() {
                return Some(right);
            }
        }
        None
    }
}

/// Whether `window` is Tock's main window: a titled window carrying the app's own title.
unsafe fn is_main_window(window: *mut AnyObject) -> bool {
    let title: *mut AnyObject = msg_send![window, title];
    if title.is_null() {
        return false;
    }
    let text: *const std::ffi::c_char = msg_send![title, UTF8String];
    if text.is_null() {
        return false;
    }
    unsafe { CStr::from_ptr(text).to_bytes() == b"Tock" }
}
