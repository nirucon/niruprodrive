# niruprodrive 0.5.0 (2026-12-12)

Nirufont via NIRUKIT 0.11.0; old fonts remain the fallback. The text is
drawn in Nirufont Mono (NIRUKIT's font pattern: Nirufont Mono,
JetBrainsMono Nerd Font, JetBrains Mono, DejaVu Sans Mono) when Nirufont
is installed; without it the app looks as before. A `font_path` the user
set still wins.

# niruprodrive 0.4.0 (2026-12-07)

The suite's key standard and look from NIRUKIT 0.6.0 (`nirukit::keys`,
`nirukit::look`); needs NIRUKIT 0.6.0.

- `?` and `F1` open the suite's help overlay with every key, drawn from the
  same key table the keys are read from. In the folder field `?` types and
  `F1` shows the keys. `Esc`, `?`, `F1`, `q` or a click outside closes the
  overlay; the footer says `? keys`.
- `Shift+Tab` goes to the tab before (it did nothing). `Ctrl+Q` quits and
  `Ctrl+W` closes the window from the folder field and from a question too.
- All earlier keys keep working with the same modifiers as before (as
  hidden entries of the key table): with or without Shift (`Shift+C` is
  still the link for 7 days), Alt with a key acts as the key, Ctrl+Q,
  Ctrl+W and Ctrl+O also with Shift or Alt, and a question still takes
  `y`, `n`, Enter and Esc with any modifier.
- HiDPI: one scale source. When the suite's scale is set (`NIRU_UI_SCALE`,
  or `ui_scale` in `~/.config/niruwm/appearance.toml`) the window follows
  it; otherwise it keeps the size it takes from NIRUWM's font size, as
  before, so a window that looks right today does not grow (also not on a
  host with `Xft.dpi` above 96). Read at start; the help overlay uses the
  same scale.
- A settings file that cannot be written reads "Could not save the
  settings: REASON".

# niruprodrive 0.3.0

- Built on the X layer of NIRUKIT: the tray icon (XEmbed), the pop-up menu
  with its pointer and keyboard grab, the clipboard for links and files
  dropped on the window now use the shared toolkit's code, and this
  program's own copy of it is gone (about 490 lines fewer). Kept here, as
  before: showing and withdrawing the window on the workspace being looked
  at, and the keys (Shift only).
- Same look and behaviour: the 27 golden images are identical pixel for
  pixel; the clipboard still offers `TARGETS`, `UTF8_STRING`, `STRING` and
  `TEXT` on CLIPBOARD and PRIMARY; drops answer as before.
- Faster start: the atoms are asked for in two round trips instead of 28
  one by one, and the tray's size is kept from its events instead of asked
  for at every paint. First frame (median of 2 x 10 starts under strace in
  Xvfb) about 3.2 ms instead of 3.8 ms; resident memory the same (about
  5.4 MB); the binary is 1,487,672 bytes (was 1,436,152, +3.6 %).
- A link larger than one X request now goes with INCR instead of being
  lost (never seen in practice: links are short).
- New test `tests/tray.sh`: the icon docks into a fake system tray, is
  painted, a left click shows and withdraws the window, a right click opens
  the menu (holding the pointer) and a click outside closes it, and a tray
  that starts later gets the icon again. `tests/xvfb.sh` also checks the
  primary selection and the clipboard's targets, and takes `XVFB_DISPLAY`.

# niruprodrive 0.2.0

- Built on NIRUKIT (the shared toolkit of the NIRUX GUI apps) for the
  canvas, the text and the theme: one fix there reaches this window too.
  Its own copies are gone; the tray icon, the menus, dropped files and the
  socket are as before.
- Same look: the 27 golden images (every tab, sign-in, the Drive, a row's
  menu, the unlink question, the add-a-folder field, in three themes) are
  identical pixel for pixel.
- Faster first frame (about 29 ms instead of 46 ms in a test X server):
  the font file is mapped instead of read, and the answer of `fc-match` is
  kept in `~/.cache/niruprodrive`. Private memory is about 250 kB smaller;
  the resident size counts the mapped font pages (about 5.4 MB, was 5.0).
- A user theme follows the suite's rules: the `[colors]` of
  `~/.config/niruwm/appearance.toml` apply on top of a theme file too.

# niruprodrive 0.1.6

- A tray click or a key is never left waiting. Events that arrived while
  the window was painted sat in the X connection's queue, and the service
  slept until the next event or a minute had passed: about one tray click or
  Escape in ten did nothing at first.

# niruprodrive 0.1.5

- Closing the window tells the window manager it is withdrawn (ICCCM), also
  when the window manager had hidden it on another workspace. Before, the
  window could come back empty (black) on that workspace, taking half of it.

# niruprodrive 0.1.4

- The service stays up. A small supervisor starts it again when it is
  killed or stopped by a signal sent to it alone (on niruxwork it was
  stopped half a minute after a resume, and the cloud was gone until the
  next login). Quit, `niruprodrive quit`, a logout and a stop of both
  processes still end it; one that keeps failing is given up on.
- What stopped it is written to `~/.local/state/niruprodrive/service.log`:
  the signal and the process that sent it.
- A closed X display (a logout) ends the service, so the next login starts
  a new one with its icon instead of finding an old one without a bar.
- A reader that goes away no longer ends the service (SIGPIPE).
- The installer starts the service under the user's systemd manager when
  there is one, not inside the SSH login of a rollout.

# niruprodrive 0.1.3

- The cloud in the bar is painted whenever the bar shows it: a first paint
  before the tray had mapped it was lost and the icon stayed black.
- Signed in but no folder chosen yet: the cloud shows a dash, not a tick,
  and its name says that no folders are chosen.

# niruprodrive 0.1.2

- The window opens on the workspace you are on: a click on the cloud (or
  `niruprodrive`) brings a hidden, minimised or elsewhere-open window to
  this workspace, focused. The cloud hides it only when it is in view here.

# niruprodrive 0.1.1

- Sign-in works when the service was started by the installer: the service
  and the Proton Drive CLI now run in the home folder, not in the
  installer's temporary folder (which is deleted, and the CLI refused to
  run there: "no contact").
- The cloud in the bar is easier to see before sign-in: a full cloud in a
  light grey with a dash, instead of a faint outline.

# niruprodrive 0.1.0

The first version.

- Backup of chosen folders per computer to `My files/NIRUX/<computer>/`:
  hourly, daily or on request, waiting for mains power on a laptop. Only
  changes are sent; nothing is ever removed in the Drive, and changed files
  keep their old revisions.
- Send files by dropping them on the window, from NIRUFM or with
  `niruprodrive upload`; download with `D`; public links (also ones that
  expire) with `C`, removed with `X`.
- A pixel cloud in NIRUBAR's tray (XEmbed) with the state, a menu on
  right-click, and a window with Drive, Transfers and Backup tabs in the
  NIRU theme.
- A socket for NIRUFM: its menu sends files and copies links, and badges show
  what is backed up.
- Works through Proton's Proton Drive CLI 0.9.0, pinned and checked with
  SHA-512 by the installer. Only listing, uploading, downloading, making
  folders and links can be asked of it.
