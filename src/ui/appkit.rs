//! The few things haze asks of macOS's AppKit itself, which winit and egui have no
//! way to: hiding and showing the app, the window's saved place, the Dock icon's
//! menu, files opened with haze, whether to hold still. All on the main thread (the
//! UI's), and nothing elsewhere than macOS.

#[cfg(target_os = "macos")]
mod mac {
    use block2::RcBlock;
    use eframe::egui;
    use objc2::ffi::class_addMethod;
    use objc2::msg_send;
    use objc2::rc::Retained;
    use objc2::runtime::{AnyClass, AnyObject, Bool, Imp, Sel};
    use objc2_foundation::NSString;
    use std::collections::VecDeque;
    use std::ffi::{CStr, c_char};
    use std::path::PathBuf;
    use std::ptr::NonNull;
    use std::sync::atomic::{AtomicPtr, Ordering};
    use std::sync::{Mutex, OnceLock, PoisonError};

    /// The shared application; None before it's there.
    fn app() -> Option<*mut AnyObject> {
        let class = AnyClass::get(c"NSApplication")?;
        // SAFETY: a plain AppKit message with the types AppKit declares.
        let app: *mut AnyObject = unsafe { msg_send![class, sharedApplication] };
        (!app.is_null()).then_some(app)
    }

    /// `window` is haze's own, not a file dialog or About.
    fn is_ours(window: *mut AnyObject) -> bool {
        let Some(winit_window) = AnyClass::get(c"WinitWindow") else { return false };
        // SAFETY: as in `app`; a null window answers no.
        let ours: Bool = unsafe { msg_send![window, isKindOfClass: winit_window] };
        ours.as_bool()
    }

    /// haze's window, on screen or not.
    fn window() -> Option<*mut AnyObject> {
        let app = app()?;
        // SAFETY: plain AppKit messages to the shared application and its list of
        // windows, on the main thread, with the types AppKit declares.
        unsafe {
            let windows: *mut AnyObject = msg_send![app, windows];
            let count: usize = msg_send![windows, count];
            (0..count).map(|i| msg_send![windows, objectAtIndex: i]).find(|w| is_ours(*w))
        }
    }

    /// Send `action` to the window with the keyboard if it's one of the system's;
    /// false when it's haze's own, or there is none.
    pub fn send_to_system_window(action: &CStr) -> bool {
        let Some(app) = app() else { return false };
        // SAFETY: plain AppKit messages to the shared application, on the main
        // thread (menus are picked there), with the types AppKit declares.
        unsafe {
            let window: *mut AnyObject = msg_send![app, keyWindow];
            if window.is_null() || is_ours(window) {
                return false;
            }
            let nil: *mut AnyObject = std::ptr::null_mut();
            let _: Bool = msg_send![app, sendAction: Sel::register(action), to: nil, from: nil];
        }
        true
    }

    /// Hide haze, as ⌘H does: the Dock icon brings it back.
    pub fn hide_app() {
        let Some(app) = app() else { return };
        let nil: *mut AnyObject = std::ptr::null_mut();
        // SAFETY: a plain AppKit message on the main thread.
        let _: () = unsafe { msg_send![app, hide: nil] };
    }

    /// Bring haze back from hiding, in front.
    pub fn show_app() {
        let Some(app) = app() else { return };
        let nil: *mut AnyObject = std::ptr::null_mut();
        // SAFETY: plain AppKit messages on the main thread.
        unsafe {
            let _: () = msg_send![app, unhide: nil];
            let _: () = msg_send![app, activateIgnoringOtherApps: Bool::YES];
        }
    }

    /// What the window's place is saved as, in the app's defaults.
    const PLACE: &str = "main";

    /// Keep the window's place and size for the next start.
    pub fn save_place() {
        let Some(window) = window() else { return };
        // SAFETY: a plain AppKit message to haze's window, on the main thread.
        let _: () = unsafe { msg_send![window, saveFrameUsingName: &*NSString::from_str(PLACE)] };
    }

    /// Put the window where [`save_place`] left it, if it did. AppKit moves it onto
    /// a screen that's there when the one it was on is gone.
    pub fn restore_place() {
        let Some(window) = window() else {
            log_debug!("window place: no window yet");
            return;
        };
        // SAFETY: as in `save_place`.
        let done: Bool = unsafe { msg_send![window, setFrameUsingName: &*NSString::from_str(PLACE)] };
        log_debug!("window place restored: {}", done.as_bool());
    }

    /// "Reduce motion" is on in System Settings → Accessibility.
    pub fn reduce_motion() -> bool {
        let Some(class) = AnyClass::get(c"NSWorkspace") else { return false };
        // SAFETY: plain AppKit messages with the types AppKit declares.
        let reduce: Bool = unsafe {
            let workspace: *mut AnyObject = msg_send![class, sharedWorkspace];
            msg_send![workspace, accessibilityDisplayShouldReduceMotion]
        };
        reduce.as_bool()
    }

    static DOCK_MENU: AtomicPtr<AnyObject> = AtomicPtr::new(std::ptr::null_mut());

    type Answer = extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject) -> *mut AnyObject;

    extern "C-unwind" fn dock_menu(_: *mut AnyObject, _: Sel, _: *mut AnyObject) -> *mut AnyObject {
        DOCK_MENU.load(Ordering::Relaxed)
    }

    /// Have the application's delegate, which is winit's, answer `question` with
    /// `answer`; false if it has an answer of its own, or there is no delegate.
    ///
    /// # Safety
    /// `answer` is a function of the types AppKit declares for `question`, which
    /// `types` encodes.
    unsafe fn add_answer(question: &CStr, answer: Imp, types: *const c_char) -> bool {
        let Some(app) = app() else { return false };
        // SAFETY: a plain AppKit message; the class outlives the app, and the rest
        // is the caller's to keep.
        unsafe {
            let delegate: *mut AnyObject = msg_send![app, delegate];
            let Some(delegate) = delegate.as_ref() else { return false };
            let class = std::ptr::from_ref(delegate.class()).cast_mut();
            class_addMethod(class, Sel::register(question), answer, types).as_bool()
        }
    }

    /// Show `menu` (an NSMenu) over the Dock icon's own rows, for as long as haze
    /// runs.
    pub fn set_dock_menu(menu: *mut AnyObject) {
        // SAFETY: `menu` is a live object, kept for good; the method takes an object
        // and returns one.
        let added = unsafe {
            let Some(menu) = Retained::retain(menu) else { return };
            DOCK_MENU.store(Retained::into_raw(menu), Ordering::Relaxed);
            add_answer(c"applicationDockMenu:", std::mem::transmute::<Answer, Imp>(dock_menu), c"@@:@".as_ptr())
        };
        if !added {
            log_warn!("no Dock menu: the application's delegate has its own");
        }
    }

    /// Files the system asked haze to open, until [`next_opened`] takes them.
    static OPENED: Mutex<VecDeque<PathBuf>> = Mutex::new(VecDeque::new());
    /// The window to wake up for them, once there is one.
    static WAKE: OnceLock<egui::Context> = OnceLock::new();

    type Open = extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject, *mut AnyObject);

    /// `application:openURLs:`, for files.
    extern "C-unwind" fn open_files(_: *mut AnyObject, _: Sel, _: *mut AnyObject, urls: *mut AnyObject) {
        // SAFETY: plain Foundation messages to the array of NSURLs AppKit passes,
        // valid for the call.
        let paths: Vec<PathBuf> = unsafe {
            let count: usize = msg_send![urls, count];
            (0..count)
                .filter_map(|i| {
                    let url: *mut AnyObject = msg_send![urls, objectAtIndex: i];
                    let file: Bool = msg_send![url, isFileURL];
                    let path: Option<Retained<NSString>> = if file.as_bool() { msg_send![url, path] } else { None };
                    path.map(|path| path.to_string().into())
                })
                .collect()
        };
        log_debug!("asked to open {paths:?}");
        OPENED.lock().unwrap_or_else(PoisonError::into_inner).extend(paths);
        if let Some(ctx) = WAKE.get() {
            ctx.request_repaint();
        }
    }

    /// Have the application's delegate take the files opened with haze.
    fn take_files() {
        // SAFETY: the method takes two objects and returns nothing.
        let taken = unsafe { add_answer(c"application:openURLs:", std::mem::transmute::<Open, Imp>(open_files), c"v@:@@".as_ptr()) };
        if !taken {
            log_warn!("haze can't take files the system opens with it");
        }
    }

    /// Take the files the system opens with haze. Call before the event loop runs:
    /// those haze was started to open come before its window does, when winit's
    /// delegate is there but no code of haze's has run yet.
    pub fn accept_opened() {
        let ready = RcBlock::new(|_: NonNull<AnyObject>| take_files());
        let Some(class) = AnyClass::get(c"NSNotificationCenter") else { return };
        let name = NSString::from_str("NSApplicationWillFinishLaunchingNotification");
        let nil: *mut AnyObject = std::ptr::null_mut();
        // SAFETY: plain Foundation messages with the types it declares; the center
        // keeps the block, which runs on the thread that posts: the main one.
        unsafe {
            let center: *mut AnyObject = msg_send![class, defaultCenter];
            let _: *mut AnyObject = msg_send![center, addObserverForName: &*name, object: nil, queue: nil, usingBlock: &*ready];
        }
    }

    /// Wake `ctx` when there's something to open.
    pub fn wake_for_opened(ctx: &egui::Context) {
        let _ = WAKE.set(ctx.clone());
    }

    /// The next file the system asked haze to open.
    pub fn next_opened() -> Option<PathBuf> {
        OPENED.lock().unwrap_or_else(PoisonError::into_inner).pop_front()
    }

    /// haze runs as an app (from its bundle), which has its own icon.
    pub fn in_bundle() -> bool {
        std::env::current_exe().is_ok_and(|exe| exe.to_string_lossy().contains(".app/Contents/MacOS/"))
    }
}

#[cfg(target_os = "macos")]
pub use mac::*;

#[cfg(not(target_os = "macos"))]
mod none {
    use std::path::PathBuf;

    pub fn hide_app() {}

    pub fn show_app() {}

    pub fn save_place() {}

    pub fn restore_place() {}

    pub fn reduce_motion() -> bool {
        false
    }

    pub fn accept_opened() {}

    pub fn wake_for_opened(_: &eframe::egui::Context) {}

    pub fn next_opened() -> Option<PathBuf> {
        None
    }

    pub fn in_bundle() -> bool {
        false
    }
}

#[cfg(not(target_os = "macos"))]
pub use none::*;
