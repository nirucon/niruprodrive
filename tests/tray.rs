//! The tray icon and its menu against a real X server: NIRUPRODRIVE docks
//! into a fake system tray (one that is there at the start and one that
//! starts later), paints the icon, toggles the window on a left click, and
//! opens its pop-up menu on a right click, which a click outside closes.
//! Runs only in a private display with NIRUPRODRIVE_XVFB set:
//!
//!     tests/tray.sh [DISPLAY_NUMBER]
use std::process::{Child, Command};
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;

fn bin() -> String {
    std::env::var("NIRUPRODRIVE_TEST_BIN")
        .unwrap_or_else(|_| env!("CARGO_BIN_EXE_niruprodrive").to_string())
}

fn atom(c: &RustConnection, name: &str) -> Atom {
    c.intern_atom(false, name.as_bytes())
        .unwrap()
        .reply()
        .unwrap()
        .atom
}

fn pixel(c: &RustConnection, win: Window, x: i16, y: i16) -> u32 {
    let r = c
        .get_image(ImageFormat::Z_PIXMAP, win, x, y, 1, 1, !0)
        .unwrap()
        .reply()
        .unwrap();
    u32::from_ne_bytes([r.data[0], r.data[1], r.data[2], r.data[3]]) & 0xffffff
}

fn wait(what: &str, secs: u64, mut f: impl FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(secs);
    while !f() {
        assert!(Instant::now() < end, "timed out: {what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// A fake system tray: a window that owns `_NET_SYSTEM_TRAY_Sn`, says so
/// with MANAGER, and embeds what asks to dock (as trays do).
struct FakeTray {
    c: RustConnection,
    root: Window,
    win: Window,
    opcode: Atom,
}

impl FakeTray {
    fn start() -> Self {
        let (c, screen) = x11rb::connect(None).unwrap();
        let root = c.setup().roots[screen].root;
        let win = c.generate_id().unwrap();
        c.create_window(
            x11rb::COPY_DEPTH_FROM_PARENT,
            win,
            root,
            1100,
            760,
            100,
            30,
            0,
            WindowClass::INPUT_OUTPUT,
            x11rb::COPY_FROM_PARENT,
            &CreateWindowAux::new()
                .background_pixel(0)
                .event_mask(EventMask::SUBSTRUCTURE_NOTIFY),
        )
        .unwrap();
        c.map_window(win).unwrap();
        let sel = atom(&c, &format!("_NET_SYSTEM_TRAY_S{screen}"));
        let opcode = atom(&c, "_NET_SYSTEM_TRAY_OPCODE");
        let manager = atom(&c, "MANAGER");
        c.set_selection_owner(win, sel, x11rb::CURRENT_TIME)
            .unwrap();
        c.send_event(
            false,
            root,
            EventMask::STRUCTURE_NOTIFY,
            ClientMessageEvent::new(32, root, manager, [0, sel, win, 0, 0]),
        )
        .unwrap();
        c.flush().unwrap();
        FakeTray {
            c,
            root,
            win,
            opcode,
        }
    }

    /// Wait for a dock request and embed the icon at 24 by 24.
    fn embed(&self) -> Window {
        let end = Instant::now() + Duration::from_secs(10);
        let icon = loop {
            if let Some(Event::ClientMessage(e)) = self.c.poll_for_event().unwrap() {
                if e.type_ == self.opcode {
                    let d = e.data.as_data32();
                    assert_eq!(d[1], 0, "SYSTEM_TRAY_REQUEST_DOCK");
                    break d[2];
                }
            }
            assert!(Instant::now() < end, "no dock request");
            std::thread::sleep(Duration::from_millis(2));
        };
        let c = &self.c;
        c.change_save_set(SetMode::INSERT, icon).unwrap();
        c.reparent_window(icon, self.win, 4, 3).unwrap();
        c.configure_window(icon, &ConfigureWindowAux::new().width(24).height(24))
            .unwrap();
        c.map_window(icon).unwrap();
        c.flush().unwrap();
        icon
    }

    fn click(&self, icon: Window, button: u8) {
        let press = ButtonPressEvent {
            response_type: BUTTON_PRESS_EVENT,
            detail: button,
            sequence: 0,
            time: 0,
            root: self.root,
            event: icon,
            child: x11rb::NONE,
            root_x: 1116,
            root_y: 775,
            event_x: 12,
            event_y: 12,
            state: KeyButMask::default(),
            same_screen: true,
        };
        self.c
            .send_event(false, icon, EventMask::BUTTON_PRESS, press)
            .unwrap();
        self.c.flush().unwrap();
    }
}

/// The program, with a sandboxed home and the stand-in for the CLI.
struct Prog {
    child: Child,
    dir: std::path::PathBuf,
}

impl Prog {
    fn start(dir: &std::path::Path) -> Self {
        let home = dir.join("home");
        let run = dir.join("run");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&run).unwrap();
        std::fs::create_dir_all(dir.join("fake")).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o700)).unwrap();
        let cli = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-proton-drive");
        let child = Command::new(bin())
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .env("XDG_STATE_HOME", home.join(".local/state"))
            .env("XDG_CACHE_HOME", home.join(".cache"))
            .env("XDG_RUNTIME_DIR", &run)
            .env("FAKE_DRIVE", dir.join("fake"))
            .env("NIRUPRODRIVE_CLI", cli)
            .spawn()
            .unwrap();
        Prog {
            child,
            dir: dir.to_path_buf(),
        }
    }
}

impl Drop for Prog {
    fn drop(&mut self) {
        let _ = Command::new(bin())
            .arg("quit")
            .env("XDG_RUNTIME_DIR", self.dir.join("run"))
            .status();
        std::thread::sleep(Duration::from_millis(300));
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// The mapped pop-up menu window of the program, if one is up.
fn popup(c: &RustConnection, root: Window, kind: Atom, menu: Atom) -> Option<Window> {
    let tree = c.query_tree(root).ok()?.reply().ok()?;
    tree.children.into_iter().find(|&w| {
        let viewable = c
            .get_window_attributes(w)
            .ok()
            .and_then(|r| r.reply().ok())
            .is_some_and(|a| a.map_state == MapState::VIEWABLE && a.override_redirect);
        viewable
            && c.get_property(false, w, kind, AtomEnum::ATOM, 0, 4)
                .ok()
                .and_then(|r| r.reply().ok())
                .and_then(|r| r.value32().map(|mut v| v.any(|a| a == menu)))
                .unwrap_or(false)
    })
}

fn viewable(c: &RustConnection, w: Window) -> bool {
    c.get_window_attributes(w)
        .ok()
        .and_then(|r| r.reply().ok())
        .is_some_and(|a| a.map_state == MapState::VIEWABLE)
}

#[test]
fn docks_in_a_tray_and_opens_its_menu() {
    if std::env::var_os("NIRUPRODRIVE_XVFB").is_none() {
        eprintln!("skipped: NIRUPRODRIVE_XVFB is not set (tests/tray.sh)");
        return;
    }
    let dir = std::env::temp_dir().join(format!("niruprodrive-tray-{}", std::process::id()));
    // A tray that is there before the program starts: it docks at once.
    let tray = FakeTray::start();
    let prog = Prog::start(&dir);
    let icon = tray.embed();
    let c = &tray.c;
    // WM_CLASS of the icon is the program's.
    let class = c
        .get_property(false, icon, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 64)
        .unwrap()
        .reply()
        .unwrap()
        .value;
    assert_eq!(class, b"niruprodrive\0NIRUPRODRIVE\0");
    // The icon is painted in the theme: the cloud on its ground, not the
    // window's black.
    wait("the icon painted", 10, || {
        pixel(c, tray.win, 4 + 1, 3 + 1) != 0
    });
    let ground = pixel(c, tray.win, 4 + 1, 3 + 1);
    wait("the cloud drawn", 5, || {
        (0..24).any(|i| pixel(c, tray.win, 4 + i, 3 + 12) != ground)
    });
    // Its tooltip is the status.
    // The status arrives after the icon docks, so wait for it.
    let name = atom(c, "_NET_WM_NAME");
    let mut tip = Vec::new();
    wait("the status tooltip", 5, || {
        tip = c
            .get_property(false, icon, name, AtomEnum::ANY, 0, 64)
            .unwrap()
            .reply()
            .unwrap()
            .value;
        tip.starts_with(b"niruprodrive: ")
    });
    assert!(
        tip.starts_with(b"niruprodrive: "),
        "tooltip {:?}",
        String::from_utf8_lossy(&tip)
    );

    // A right click opens the menu, painted, with pointer and keyboard held.
    let kind = atom(c, "_NET_WM_WINDOW_TYPE");
    let menu = atom(c, "_NET_WM_WINDOW_TYPE_POPUP_MENU");
    assert!(popup(c, tray.root, kind, menu).is_none());
    tray.click(icon, 3);
    let mut m = 0;
    wait("the menu opened", 10, || {
        m = popup(c, tray.root, kind, menu).unwrap_or(0);
        m != 0
    });
    wait("the menu painted", 5, || pixel(c, m, 3, 3) != 0);
    let g = c
        .grab_pointer(
            false,
            tray.root,
            EventMask::BUTTON_PRESS,
            GrabMode::ASYNC,
            GrabMode::ASYNC,
            x11rb::NONE,
            x11rb::NONE,
            x11rb::CURRENT_TIME,
        )
        .unwrap()
        .reply()
        .unwrap();
    assert_eq!(
        g.status,
        GrabStatus::ALREADY_GRABBED,
        "the menu holds the pointer"
    );
    // A real click outside it (XTEST) closes it.
    let st = Command::new("xdotool")
        .args(["mousemove", "50", "700", "click", "1"])
        .status()
        .expect("xdotool");
    assert!(st.success());
    wait("the menu closed", 10, || {
        popup(c, tray.root, kind, menu).is_none()
    });
    wait("the pointer let go", 5, || {
        let g = c
            .grab_pointer(
                false,
                tray.root,
                EventMask::BUTTON_PRESS,
                GrabMode::ASYNC,
                GrabMode::ASYNC,
                x11rb::NONE,
                x11rb::NONE,
                x11rb::CURRENT_TIME,
            )
            .unwrap()
            .reply()
            .unwrap();
        let ok = g.status == GrabStatus::SUCCESS;
        if ok {
            c.ungrab_pointer(x11rb::CURRENT_TIME).unwrap();
            c.flush().unwrap();
        }
        ok
    });

    // A left click shows the window, another withdraws it.
    let main = {
        let mut w = 0;
        wait("the main window", 5, || {
            let tree = c.query_tree(tray.root).unwrap().reply().unwrap();
            w = tree
                .children
                .into_iter()
                .find(|&w| {
                    w != icon
                        && c.get_property(false, w, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 64)
                            .unwrap()
                            .reply()
                            .unwrap()
                            .value
                            == b"niruprodrive\0NIRUPRODRIVE\0"
                })
                .unwrap_or(0);
            w != 0
        });
        w
    };
    // Started without arguments, the window is up already.
    wait("the window shown", 5, || viewable(c, main));
    tray.click(icon, 1);
    wait("the window withdrawn", 5, || !viewable(c, main));
    tray.click(icon, 1);
    wait("the window shown again", 5, || viewable(c, main));

    // The tray goes away: the icon comes back to the root, unmapped. A new
    // tray that starts later gets it again.
    drop(tray);
    let tray = FakeTray::start();
    let icon2 = tray.embed();
    assert_eq!(icon2, icon);
    wait("the icon painted again", 10, || {
        pixel(&tray.c, tray.win, 4 + 1, 3 + 1) != 0
    });
    drop(prog);
}
