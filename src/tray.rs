//! The system tray (menu bar on macOS) icon: shows Tock again when its window was closed,
//! and quits the app from the tray menu.

use std::sync::mpsc::Receiver;

use crate::settings::Lang;

/// What the user picked from the tray icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayCommand {
    /// Bring the main window back, opening it if it was closed.
    Show,
    /// Quit the app completely.
    Quit,
}

/// The receiving side of the tray menu, owned by the app and read in `App::update`.
pub struct Tray {
    rx: Receiver<TrayCommand>,
}

impl Tray {
    pub fn try_recv(&self) -> Option<TrayCommand> {
        self.rx.try_recv().ok()
    }
}

/// Installs the tray icon with the menu in `lang`, waking the app with `wake` when an item
/// is picked. Returns `None` where the platform has no tray support.
#[cfg(target_os = "macos")]
pub fn install(lang: Lang, wake: impl Fn() + Send + Sync + 'static) -> Option<Tray> {
    mac::install(lang, wake)
}

#[cfg(not(target_os = "macos"))]
pub fn install(_lang: Lang, _wake: impl Fn() + Send + Sync + 'static) -> Option<Tray> {
    None
}

/// Updates the tray menu titles after the interface language changes.
pub fn set_language(lang: Lang) {
    #[cfg(target_os = "macos")]
    mac::set_language(lang);
    #[cfg(not(target_os = "macos"))]
    let _ = lang;
}

#[cfg(target_os = "macos")]
mod mac {
    use std::ffi::CString;
    use std::ptr;
    use std::sync::mpsc::{Sender, channel};
    use std::sync::{Mutex, OnceLock};

    use objc2::msg_send;
    use objc2::runtime::{AnyClass, AnyObject, Bool, ClassBuilder, Sel};
    use objc2::sel;

    use super::{Tray, TrayCommand};
    use crate::i18n;
    use crate::settings::Lang;

    struct Shared {
        sender: Sender<TrayCommand>,
        wake: Box<dyn Fn() + Send + Sync>,
    }

    static SHARED: OnceLock<Shared> = OnceLock::new();
    /// Raw handles to the two menu items (kept alive by the status item's menu) so their
    /// titles can follow the interface language. Stored as addresses because the objects
    /// are only touched on the main thread.
    static ITEMS: Mutex<Option<(usize, usize)>> = Mutex::new(None);

    fn post(command: TrayCommand) {
        if let Some(shared) = SHARED.get() {
            let _ = shared.sender.send(command);
            (shared.wake)();
        }
    }

    extern "C" fn menu_clicked(_this: &AnyObject, _cmd: Sel, sender: *mut AnyObject) {
        // SAFETY: AppKit calls this on the main thread with the NSMenuItem as sender.
        let tag: isize = unsafe { msg_send![sender, tag] };
        post(if tag == 1 {
            TrayCommand::Quit
        } else {
            TrayCommand::Show
        });
    }

    fn handler_class() -> Option<&'static AnyClass> {
        static CLASS: OnceLock<Option<&'static AnyClass>> = OnceLock::new();
        *CLASS.get_or_init(|| {
            let superclass = AnyClass::get("NSObject")?;
            let mut builder = ClassBuilder::new("TockTrayHandler", superclass)?;
            // SAFETY: the method takes self, _cmd and the menu item sender, returning void.
            unsafe {
                builder.add_method(
                    sel!(tockTrayClicked:),
                    menu_clicked as extern "C" fn(_, _, _),
                );
            }
            Some(builder.register())
        })
    }

    fn ns_string(text: &str) -> *mut AnyObject {
        let c = CString::new(text).unwrap_or_default();
        let class = AnyClass::get("NSString").expect("NSString");
        // SAFETY: class and C string are valid.
        unsafe { msg_send![class, stringWithUTF8String: c.as_ptr()] }
    }

    pub(super) fn install(lang: Lang, wake: impl Fn() + Send + Sync + 'static) -> Option<Tray> {
        let (sender, rx) = channel();
        if SHARED
            .set(Shared {
                sender,
                wake: Box::new(wake),
            })
            .is_err()
        {
            return None;
        }
        let handler_cls = handler_class()?;
        // SAFETY: all messages go to AppKit objects on the main thread; every returned
        // object is either retained by AppKit (the status item and its menu) or leaked for
        // the lifetime of the process.
        unsafe {
            let ns_string_cls = AnyClass::get("NSString").expect("NSString");
            let empty: *mut AnyObject =
                msg_send![ns_string_cls, stringWithUTF8String: c"".as_ptr()];
            let symbol = ns_string("checkmark.circle");
            let image_cls = AnyClass::get("NSImage").expect("NSImage");
            let image: *mut AnyObject = msg_send![
                image_cls,
                imageWithSystemSymbolName: symbol,
                accessibilityDescription: ptr::null::<AnyObject>()
            ];
            if !image.is_null() {
                let _: () = msg_send![image, setTemplate: Bool::YES];
            }
            let bar_cls = AnyClass::get("NSStatusBar").expect("NSStatusBar");
            let bar: *mut AnyObject = msg_send![bar_cls, systemStatusBar];
            // NSVariableStatusItemLength is -1.
            let status: *mut AnyObject = msg_send![bar, statusItemWithLength: -1.0_f64];
            if status.is_null() {
                return None;
            }
            // Keep the status item alive for the life of the process.
            let _: *mut AnyObject = msg_send![status, retain];
            let button: *mut AnyObject = msg_send![status, button];
            if !image.is_null() && !button.is_null() {
                let _: () = msg_send![button, setImage: image];
                let tooltip = ns_string("Tock");
                let _: () = msg_send![button, setToolTip: tooltip];
            }
            let handler: *mut AnyObject = msg_send![handler_cls, new];
            let menu_cls = AnyClass::get("NSMenu").expect("NSMenu");
            let menu: *mut AnyObject = msg_send![menu_cls, alloc];
            let menu: *mut AnyObject = msg_send![menu, init];
            let _: () = msg_send![menu, setAutoenablesItems: Bool::NO];
            let item_cls = AnyClass::get("NSMenuItem").expect("NSMenuItem");
            let strings = i18n::strings(lang);
            let make_item = |title: &str, tag: isize| -> *mut AnyObject {
                let title = ns_string(title);
                let item: *mut AnyObject = msg_send![item_cls, alloc];
                let item: *mut AnyObject = msg_send![
                    item,
                    initWithTitle: title,
                    action: sel!(tockTrayClicked:),
                    keyEquivalent: empty
                ];
                let _: () = msg_send![item, setTarget: handler];
                let _: () = msg_send![item, setTag: tag];
                let _: () = msg_send![menu, addItem: item];
                item
            };
            let show = make_item(strings.tray_show, 0);
            let separator: *mut AnyObject = msg_send![item_cls, separatorItem];
            let _: () = msg_send![menu, addItem: separator];
            let quit = make_item(strings.tray_quit, 1);
            let _: () = msg_send![status, setMenu: menu];
            if let Ok(mut items) = ITEMS.lock() {
                *items = Some((show as usize, quit as usize));
            }
        }
        Some(Tray { rx })
    }

    pub fn set_language(lang: Lang) {
        let Ok(items) = ITEMS.lock() else {
            return;
        };
        let Some((show, quit)) = *items else {
            return;
        };
        let strings = i18n::strings(lang);
        // SAFETY: the menu items are retained by the status item for the process lifetime,
        // and this runs on the main thread inside the app's frame.
        unsafe {
            let show = show as *mut AnyObject;
            let quit = quit as *mut AnyObject;
            let _: () = msg_send![show, setTitle: ns_string(strings.tray_show)];
            let _: () = msg_send![quit, setTitle: ns_string(strings.tray_quit)];
        }
    }
}
