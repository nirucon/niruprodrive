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
        // Ctrl with Shift, and Shift with Esc, did the same before the
        // key table.
        .bind("~Shift+Esc", K::Close, "")
        .bind("~Ctrl+Shift+Q", K::Quit, "")
        .bind("~Ctrl+Shift+W", K::Hide, "")
        .bind("Ctrl+O, ~Ctrl+Shift+O", K::SignOut, "Sign out")
        .bind("1, ~2, ~3", K::Tab, "A tab: 1 Drive, 2 Transfers, 3 Backup")
        .bind("Tab", K::NextTab, "The next tab")
        .bind("Shift+Tab", K::PrevTab, "The tab before")
        .bind("Up, ~Shift+Up, ~Alt+Up", K::Up, "Move up")
        .bind("Down, ~Shift+Down, ~Alt+Down", K::Down, "Move down")
        .bind(
            "Enter, ~KP_Enter, ~Shift+Enter, ~Shift+KP_Enter",
            K::Enter,
            "Open the folder or file; sign in",
        )
        .bind(
            "F5, ~Shift+F5",
            K::Refresh,
            "Drive: list the folder again; Backup: read the settings file again",
        )
        .section("Drive")
        .bind("PgUp, ~Shift+PgUp", K::PageUp, "Up a page")
        .bind("PgDn, ~Shift+PgDn", K::PageDown, "Down a page")
        .bind("Home, ~Shift+Home", K::Home, "To the first")
        .bind("End, ~Shift+End", K::End, "To the last")
        .bind("Backspace, ~Shift+Backspace", K::Parent, "Up one folder")
        .bind("d, ~D", K::Download, "Download")
        .bind(
            "c",
            K::Copy,
            "Copy a link (Transfers: of the upload; sign-in: the sign-in link)",
        )
        .bind("C", K::LinkWeek, "Copy a link for 7 days")
        .bind("x, ~X", K::Unlink, "Remove the link")
        .section("Transfers and Backup")
        .bind(
            "Delete, ~Shift+Delete",
            K::Delete,
            "Transfers: clear the finished; Backup: stop backing up the folder",
        )
        .bind("a, ~A", K::Add, "Backup: add a folder")
        .bind("b, ~B", K::BackupNow, "Backup: back up now")
        .bind("p, ~P", K::Pause, "Backup: pause or go on")
        .bind("s, ~S", K::Schedule, "Backup: how often")
        .bind(
            "o, ~O",
            K::O,
            "Backup: on battery or not; sign-in: open the sign-in link",
        )
        .bind("e, ~E", K::EditConfig, "Backup: open the settings file")
        .bind("r", K::Retry, "Sign-in: try again")
        .section("Questions")
        .bind("y, ~Y", K::Yes, "Yes (Enter too)")
        .bind("n, ~N", K::No, "No (Esc too)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_key_table_is_sound() {
        let t = table();
        assert!(t.problems().is_empty(), "{:?}", t.problems());
        assert_eq!(t.keys_for(K::Help), "?, F1");
        assert_eq!(t.keys_for(K::Hide), "Ctrl+W");
        assert_eq!(t.keys_for(K::Quit), "Ctrl+Q");
        assert_eq!(t.keys_for(K::Close), "Esc");
    }
}
