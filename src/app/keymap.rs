//! NIRUPRODRIVE's keys: one table for what a key does and for the help
//! overlay (`?`, `F1`), so the two cannot drift apart. The suite's
//! standard keys come first. A key that does one thing in a tab and a
//! like thing in another (`c` copies a link, `Delete` takes away, `Esc`
//! stops or closes) is one entry, and the tab decides.
use nirukit::keys::{Keymap, Standard};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum K {
    Help,
    /// Esc: a dialog, then what runs (a transfer, the backup), then the
    /// window.
    Close,
    Quit,
    /// Ctrl+W: hide the window; NIRUPRODRIVE stays in the tray.
    Hide,
    SignOut,
    Tab,
    NextTab,
    PrevTab,
    Up,
    Down,
    PageUp,
    PageDown,
    Home,
    End,
    Enter,
    Refresh,
    Parent,
    Download,
    Copy,
    LinkWeek,
    Unlink,
    Delete,
    Retry,
    Add,
    BackupNow,
    Pause,
    Schedule,
    O,
    EditConfig,
    Yes,
    No,
}

pub fn table() -> Keymap<K> {
    Keymap::new()
        .standard(Standard {
            help: K::Help,
            close: K::Close,
            quit: Some(K::Quit),
            close_window: Some(K::Hide),
            find: None,
        })
        // Before the key table a key did the same with Shift or Alt held
        // (and Ctrl+Q, Ctrl+W, Ctrl+O with Shift or Alt): those stay,
        // hidden. The keys of a question are read as before (`y`, `n`,
        // Enter and Esc with any modifier).
        .bind(&also("~Esc", NC), K::Close, "")
        .bind(&also("~Ctrl+Q", NC), K::Quit, "")
        .bind(&also("~Ctrl+W", NC), K::Hide, "")
        .bind(&also("Ctrl+O", NC), K::SignOut, "Sign out")
        .bind(
            &also("1, ~2, ~3", ALT),
            K::Tab,
            "A tab: 1 Drive, 2 Transfers, 3 Backup",
        )
        .bind(&also("Tab", ALT), K::NextTab, "The next tab")
        .bind("Shift+Tab", K::PrevTab, "The tab before")
        .bind(&also("Up", NC), K::Up, "Move up")
        .bind(&also("Down", NC), K::Down, "Move down")
        .bind(
            &also("Enter, ~KP_Enter", NC),
            K::Enter,
            "Open the folder or file; sign in",
        )
        .bind(
            &also("F5", NC),
            K::Refresh,
            "Drive: list the folder again; Backup: read the settings file again",
        )
        .section("Drive")
        .bind(&also("PgUp", NC), K::PageUp, "Up a page")
        .bind(&also("PgDn", NC), K::PageDown, "Down a page")
        .bind(&also("Home", NC), K::Home, "To the first")
        .bind(&also("End", NC), K::End, "To the last")
        .bind(&also("Backspace", NC), K::Parent, "Up one folder")
        .bind(&also("d, ~D", ALT), K::Download, "Download")
        .bind(
            &also("c", ALT),
            K::Copy,
            "Copy a link (Transfers: of the upload; sign-in: the sign-in link)",
        )
        .bind(&also("C", ALT), K::LinkWeek, "Copy a link for 7 days")
        .bind(&also("x, ~X", ALT), K::Unlink, "Remove the link")
        .section("Transfers and Backup")
        .bind(
            &also("Delete", NC),
            K::Delete,
            "Transfers: clear the finished; Backup: stop backing up the folder",
        )
        .bind(&also("a, ~A", ALT), K::Add, "Backup: add a folder")
        .bind(&also("b, ~B", ALT), K::BackupNow, "Backup: back up now")
        .bind(&also("p, ~P", ALT), K::Pause, "Backup: pause or go on")
        .bind(&also("s, ~S", ALT), K::Schedule, "Backup: how often")
        .bind(
            &also("o, ~O", ALT),
            K::O,
            "Backup: on battery or not; sign-in: open the sign-in link",
        )
        .bind(
            &also("e, ~E", ALT),
            K::EditConfig,
            "Backup: open the settings file",
        )
        .bind(&also("r", ALT), K::Retry, "Sign-in: try again")
        .section("Questions")
        .bind("y, ~Y", K::Yes, "Yes (Enter too)")
        .bind("n, ~N", K::No, "No (Esc too)")
}

/// Shift, Alt or both.
const NC: &[&str] = &["Shift", "Alt", "Alt+Shift"];
const ALT: &[&str] = &["Alt"];

/// `keys` and, hidden, each of them with each modifier set in `mods`: the
/// modifiers that did not change a key before the key table. An upper-case
/// letter is Shift and its key under Ctrl or Alt.
fn also(keys: &str, mods: &[&str]) -> String {
    let mut out = keys.to_string();
    for k in keys.split(',').map(str::trim).filter(|k| !k.is_empty()) {
        let k = k.trim_start_matches('~');
        let mut cs = k.chars();
        let key = match (cs.next(), cs.next()) {
            (Some(c), None) if c.is_ascii_uppercase() => {
                format!("Shift+{}", c.to_ascii_lowercase())
            }
            _ => k.to_string(),
        };
        for m in mods {
            out.push_str(&format!(", ~{m}+{key}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use nirukit::shell::KeyEv;

    #[test]
    fn the_key_table_is_sound() {
        let t = table();
        assert!(t.problems().is_empty(), "{:?}", t.problems());
        assert_eq!(t.keys_for(K::Help), "?, F1");
        assert_eq!(t.keys_for(K::Hide), "Ctrl+W");
        assert_eq!(t.keys_for(K::Quit), "Ctrl+Q");
        assert_eq!(t.keys_for(K::Close), "Esc");
    }

    #[test]
    fn the_keys_from_before_the_table_still_work() {
        let t = table();
        let ev = |sym: u32, ctrl, shift, alt, ch: Option<char>| KeyEv {
            sym,
            ctrl,
            shift,
            alt,
            logo: false,
            base: ch.map_or(sym, |c| c.to_ascii_lowercase() as u32),
            ch,
        };
        assert_eq!(
            t.lookup(&ev(0x71, true, false, true, Some('q'))),
            Some(K::Quit)
        );
        assert_eq!(
            t.lookup(&ev(0x57, true, true, true, Some('W'))),
            Some(K::Hide)
        );
        assert_eq!(
            t.lookup(&ev(0x6f, true, false, true, Some('o'))),
            Some(K::SignOut)
        );
        assert_eq!(
            t.lookup(&ev(0xff1b, false, false, true, None)),
            Some(K::Close)
        );
        assert_eq!(
            t.lookup(&ev(0x32, false, false, true, Some('2'))),
            Some(K::Tab)
        );
        assert_eq!(
            t.lookup(&ev(0x64, false, false, true, Some('d'))),
            Some(K::Download)
        );
        assert_eq!(
            t.lookup(&ev(0x43, false, true, true, Some('C'))),
            Some(K::LinkWeek)
        );
        assert_eq!(
            t.lookup(&ev(0x63, false, false, true, Some('c'))),
            Some(K::Copy)
        );
        assert_eq!(
            t.lookup(&ev(0xff0d, false, true, true, None)),
            Some(K::Enter)
        );
        assert_eq!(
            t.lookup(&ev(0xff55, false, false, true, None)),
            Some(K::PageUp)
        );
        assert_eq!(
            t.lookup(&ev(0xffff, false, true, false, None)),
            Some(K::Delete)
        );
    }
}
