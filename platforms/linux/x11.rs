//! A single EWMH desktop window spanning the X screen. mpv embeds its own child.
use std::ffi::{c_char, c_int, c_uint, c_ulong, c_void, CStr};

type Display = *mut c_void;
type Xid = c_ulong;

#[link(name = "X11")]
extern "C" {
    fn XOpenDisplay(name: *const c_char) -> Display;
    fn XDefaultRootWindow(d: Display) -> Xid;
    fn XDefaultScreen(d: Display) -> c_int;
    fn XDisplayWidth(d: Display, screen: c_int) -> c_int;
    fn XDisplayHeight(d: Display, screen: c_int) -> c_int;
    fn XCreateSimpleWindow(
        d: Display,
        parent: Xid,
        x: c_int,
        y: c_int,
        width: c_uint,
        height: c_uint,
        border: c_uint,
        border_pixel: c_ulong,
        background: c_ulong,
    ) -> Xid;
    fn XInternAtom(d: Display, name: *const c_char, only_if_exists: c_int) -> Xid;
    fn XChangeProperty(
        d: Display,
        w: Xid,
        property: Xid,
        kind: Xid,
        format: c_int,
        mode: c_int,
        data: *const u8,
        len: c_int,
    ) -> c_int;
    fn XStoreName(d: Display, w: Xid, name: *const c_char) -> c_int;
    fn XMapWindow(d: Display, w: Xid) -> c_int;
    fn XLowerWindow(d: Display, w: Xid) -> c_int;
    fn XSync(d: Display, discard: c_int) -> c_int;
    fn XCloseDisplay(d: Display) -> c_int;
}

pub struct Desktop {
    display: Display,
    pub id: u64,
}

impl Desktop {
    pub fn open() -> Result<Self, String> {
        // The connection owns the window and lives until the child player exits.
        unsafe {
            let d = XOpenDisplay(std::ptr::null());
            if d.is_null() {
                return Err("No X11 display. Run inside a desktop session.".into());
            }
            let screen = XDefaultScreen(d);
            let w = XCreateSimpleWindow(
                d,
                XDefaultRootWindow(d),
                0,
                0,
                XDisplayWidth(d, screen) as u32,
                XDisplayHeight(d, screen) as u32,
                0,
                0,
                0,
            );
            let atom = |name: &CStr| XInternAtom(d, name.as_ptr(), 0);
            let set_atoms = |name, values: &[Xid]| {
                // Xlib takes native longs for 32-bit protocol properties.
                XChangeProperty(
                    d,
                    w,
                    atom(name),
                    atom(c"ATOM"),
                    32,
                    0,
                    values.as_ptr().cast(),
                    values.len() as c_int,
                );
            };
            set_atoms(
                c"_NET_WM_WINDOW_TYPE",
                &[atom(c"_NET_WM_WINDOW_TYPE_DESKTOP")],
            );
            set_atoms(
                c"_NET_WM_STATE",
                &[
                    atom(c"_NET_WM_STATE_BELOW"),
                    atom(c"_NET_WM_STATE_STICKY"),
                    atom(c"_NET_WM_STATE_SKIP_TASKBAR"),
                    atom(c"_NET_WM_STATE_SKIP_PAGER"),
                ],
            );
            let all_desktops: c_ulong = 0xffffffff;
            XChangeProperty(
                d,
                w,
                atom(c"_NET_WM_DESKTOP"),
                atom(c"CARDINAL"),
                32,
                0,
                (&all_desktops as *const c_ulong).cast(),
                1,
            );
            XStoreName(d, w, c"Wallpaperio".as_ptr());
            XMapWindow(d, w);
            XLowerWindow(d, w);
            XSync(d, 0);
            Ok(Self {
                display: d,
                id: w as u64,
            })
        }
    }
}

impl Drop for Desktop {
    fn drop(&mut self) {
        unsafe {
            XCloseDisplay(self.display);
        }
    }
}
