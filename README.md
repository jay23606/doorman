# Doorman

Set it as your default browser and every link you click asks where to open:
which browser, and which profile, Safari profiles included.

A Spotlight-like panel pops up. Type to filter, move with the arrow keys,
open with Return or a click. ⌘1 to ⌘9 (Ctrl on Linux) open a row by its
position. Escape opens nothing, and so does a click elsewhere on macOS.
Drag a row by its handle to reorder; the order is remembered.

macOS 26 or later, or Linux with GTK 4.12 or later. Windows has no picker
yet; that and more are in [ROADMAP.md](ROADMAP.md).

## What it finds

- Chrome, Brave, Edge, Vivaldi and Chromium, one row per profile, with the
  picture Chrome shows for it: the account photo, the built-in avatar
  picked, or the initial on the profile's color. Each also gets a Private
  row, for a window that keeps no history, and a Guest row, which also
  leaves out your bookmarks, extensions and settings.
- On macOS, Safari: one row per profile, or plain Safari without profiles,
  then a Private row. A profile link opens as a tab in that profile's window
  in front, if one is open and Safari is in English. Otherwise, since Safari
  has no way to launch a profile or a private window, Doorman clicks its File
  menu for you. Doorman reads that menu while Safari is open and remembers it
  for when Safari is closed; until then there is only a plain Safari row. A
  private window is recognised by its English title, so with Safari in
  another language it opens without the link. With Full Disk Access each
  profile row shows the profile's symbol, and profiles removed while Safari
  was closed drop out of the list.

The browser's own icon sits smaller on the corner of a profile's picture.

On Linux, Doorman looks for those browsers as distro packages in `/usr/bin`
and as Flatpaks, installed system-wide or for your user, and for Chromium and
Brave as Snaps in `/snap/bin`. The Snap and Flatpak support is untested: it
follows documented and reported paths, and none has been run. A Flatpak
installed both system-wide and for your user is listed twice.

## Rules

A rule opens matching links without showing the panel, by text in the link,
day and time or, on macOS, the app the link came from:

```json
[{ "url": "github.com", "browser": "Chrome", "profile": "Work" }]
```

Where to write them, and every key, are in [docs/rules.md](docs/rules.md).

## Install

- [macOS](docs/install-macos.md): build, sign, and grant the permissions
  each feature needs.
- [Linux](docs/install-linux.md): a prebuilt x86_64 build or from source.

## Contributing

How to build, test and release Doorman is in
[CONTRIBUTING.md](CONTRIBUTING.md) and [TESTING.md](TESTING.md).

## Privacy

Links never leave your computer. Doorman keeps the order you drag the rows
into and, on macOS, the names in Safari's profile menu, in
`~/Library/Application Support/Doorman/` on macOS, and on Linux in
`$XDG_CONFIG_HOME/doorman/`, which is `~/.config/doorman/` unless set. It
reads the rules you may write there, and never changes them. On macOS it
asks the system which app sent each link, to match the rules, and does not
store the answer. Doorman reads each browser's profile list and pictures,
and from Safari's tabs database only the profile rows, then hands the link
to the browser you pick, nothing else.

On macOS the panel asks the system to keep it out of screen capture.
Sharing the whole screen in Google Meet on Safari leaves it out. Developers report that apps
calling ScreenCaptureKit themselves can still capture such windows since
macOS 15, so check before relying on it in Zoom, Teams, Slack, Chrome or a
screen recorder. Sharing a single window or app never shows it, since the
panel is another app's window. On Linux nothing hides it from capture.

## License

0BSD: do what you want with it.
