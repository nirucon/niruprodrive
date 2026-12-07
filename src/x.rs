//! X11 on NIRUKIT's X layer: the window, the icon in the bar's tray
//! (`nirukit::tray`), the pop-up menu (a NIRUKIT pop-up window), the
//! clipboard for links (`nirukit::clip`) and files dropped on the window
//! (`nirukit::xdnd`). What stays here is this program's own: showing and
//! withdrawing the window on the workspace being looked at, and its keysym
//! rule (Shift only).
use nirukit::tray::Tray;
use nirukit::x::{Ext, Kind, Spec, SubKind, SubSpec};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::wrapper::ConnectionExt as _;

pub type Res<T> = Result<T, Box<dyn std::error::Error>>;

pub struct X {
    /// NIRUKIT's X: the connection and the main window (unmapped while
    /// closed: it also owns the clipboard).
    pub kit: nirukit::x::X,
    /// The atoms of selections, drag and drop and the tray.
    pub ext: Ext,
    pub mapped: bool,
    /// The tray icon and the bar that holds it.
    pub tray: Tray,
    pub menu: Window,
}

impl std::ops::Deref for X {
    type Target = nirukit::x::X;
    fn deref(&self) -> &nirukit::x::X {
        &self.kit
    }
}

impl std::ops::DerefMut for X {
    fn deref_mut(&mut self) -> &mut nirukit::x::X {
        &mut self.kit
    }
}

impl X {
    pub fn open() -> Res<Self> {
        let mut kit = nirukit::x::X::open(&Spec {
            pos: (0, 0),
            size: (820, 540),
            min: (0, 0),
            title: "niruprodrive",
            class: "niruprodrive\0NIRUPRODRIVE",
            kind: Kind::Normal,
        })?;
        let ext = kit.ext();
        let tray = Tray::new(&mut kit, "niruprodrive")?;
        let menu = kit.open_sub(&SubSpec {
            kind: SubKind::Popup,
            pos: (0, 0),
            size: (1, 1),
            title: "",
        })?;
        kit.set_xdnd_aware(kit.win)?;
        kit.c.flush()?;
        Ok(X {
            kit,
            ext,
            mapped: false,
            tray,
            menu,
        })
    }

    pub fn fd(&self) -> i32 {
        use std::os::fd::AsRawFd;
        self.kit.c.stream().as_raw_fd()
    }

    pub fn poll(&self) -> Option<Event> {
        self.kit.c.poll_for_event().ok().flatten()
    }

    pub fn flush(&self) {
        let _ = self.kit.c.flush();
    }

    /// Ask the bar's tray to take the icon. False when there is no tray
    /// (yet: a MANAGER message says when one starts).
    pub fn dock(&mut self) -> bool {
        let mut t = self.tray;
        let ok = t.dock(&mut self.kit);
        self.tray = t;
        ok
    }

    fn cardinal(&self, w: Window, a: Atom) -> Option<u32> {
        self.kit
            .c
            .get_property(false, w, a, AtomEnum::CARDINAL, 0, 1)
            .ok()?
            .reply()
            .ok()?
            .value32()?
            .next()
    }

    fn current_desktop(&self) -> Option<u32> {
        let a = self.kit.atom("_NET_CURRENT_DESKTOP");
        self.cardinal(self.kit.root, a)
    }

    /// The window is on screen on the workspace being looked at (not hidden,
    /// not minimised, not on another workspace).
    pub fn visible_here(&self) -> bool {
        let viewable = self
            .kit
            .c
            .get_window_attributes(self.kit.win)
            .ok()
            .and_then(|c| c.reply().ok())
            .is_some_and(|a| a.map_state == MapState::VIEWABLE);
        if !self.mapped || !viewable {
            return false;
        }
        match (
            self.cardinal(self.kit.win, self.kit.atoms.net_wm_desktop),
            self.current_desktop(),
        ) {
            (Some(0xFFFF_FFFF), _) => true,
            (Some(mine), Some(current)) => mine == current,
            _ => true,
        }
    }

    /// Show the window on the workspace being looked at: a window that was
    /// hidden, minimised or left on another workspace comes here, focused.
    pub fn show(&mut self) {
        let (c, win, root) = (&self.kit.c, self.kit.win, self.kit.root);
        if let Some(current) = self.current_desktop() {
            let desk = self.kit.atoms.net_wm_desktop;
            // Read by the window manager when it maps the window …
            let _ =
                c.change_property32(PropMode::REPLACE, win, desk, AtomEnum::CARDINAL, &[current]);
            // … and the request that moves one it already manages.
            let ev = ClientMessageEvent::new(32, win, desk, [current, 2, 0, 0, 0]);
            let _ = c.send_event(
                false,
                root,
                EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
                ev,
            );
        }
        let _ = c.map_window(win);
        let _ = c.configure_window(win, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
        // Ask the window manager to focus it (EWMH); this also restores a
        // minimised window.
        let ev = ClientMessageEvent::new(
            32,
            win,
            self.kit.atoms.net_active,
            [2, x11rb::CURRENT_TIME, 0, 0, 0],
        );
        let _ = c.send_event(
            false,
            root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            ev,
        );
        self.mapped = true;
        self.flush();
    }

    /// Withdraw the window (ICCCM 4.1.4): unmap it and tell the window
    /// manager with a synthetic UnmapNotify on the root. The second part
    /// matters when the window manager has already hidden the window on
    /// another workspace: the unmap then makes no event, and without the
    /// notice the window came back empty on the next visit there.
    pub fn hide(&mut self) {
        let (c, win, root) = (&self.kit.c, self.kit.win, self.kit.root);
        let _ = c.unmap_window(win);
        let ev = UnmapNotifyEvent {
            response_type: UNMAP_NOTIFY_EVENT,
            sequence: 0,
            event: root,
            window: win,
            from_configure: false,
        };
        let _ = c.send_event(
            false,
            root,
            EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY,
            ev,
        );
        self.mapped = false;
        self.flush();
    }

    pub fn show_menu(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let m = self.menu;
        self.kit
            .show_sub(m, Some((x, y)), Some((w.max(1) as u32, h.max(1) as u32)));
        // Clicks outside close it: hold the pointer and keys while it is up.
        self.kit.grab_popup(m);
    }

    pub fn hide_menu(&mut self) {
        self.kit.ungrab();
        let m = self.menu;
        self.kit.hide_sub(m);
    }

    /// The NIRU theme on the root window, without trailing NULs or blanks.
    pub fn root_theme(&self) -> Option<String> {
        let s = self.kit.root_theme()?;
        let s = s.trim_end_matches('\0').trim().to_string();
        (!s.is_empty()).then_some(s)
    }

    /// The keysym of a key: Shift only (no Caps Lock or AltGr), as before.
    pub fn keysym(&self, keycode: u8, state: KeyButMask) -> u32 {
        let (min, per, keysyms) = self.kit.keymap();
        let i = (keycode.saturating_sub(min)) as usize * per as usize;
        let shift = state.contains(KeyButMask::SHIFT);
        let get = |k: usize| keysyms.get(i + k).copied().unwrap_or(0);
        let low = get(0);
        let high = get(1);
        if shift && high != 0 {
            high
        } else if shift && (0x61..=0x7a).contains(&low) {
            low - 0x20
        } else {
            low
        }
    }
}
