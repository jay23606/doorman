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

A rule opens matching links without showing the panel. Write them in
`rules.json`, in `~/Library/Application Support/Doorman/` on macOS and in
`$XDG_CONFIG_HOME/doorman/` on Linux, which is `~/.config/doorman/` unless
set:

```json
[
  { "url": "github.com", "browser": "Chrome", "profile": "Work" },
  { "app": "Slack", "browser": "Brave", "profile": "Work" },
  { "days": ["Mon", "Tue", "Wed", "Thu", "Fri"], "hours": "09:00-18:00",
    "browser": "Chrome", "profile": "Work" }
]
```

| Key | Meaning |
|---|---|
| `browser` | Required. The browser as the panel names it, such as `Chrome`. |
| `profile` | The profile as the panel names it. Leave it out for a row without one, such as plain `Safari`; Chrome-family rows always have one. |
| `url` | Text found anywhere in the link, in any case. `github` also matches a search for it; `github.com` is narrower. |
| `app` | macOS only. The app the link came from, in any case: its bundle id, the name it shows or the name of its file, such as `WhatsApp`. |
| `days` | Any of `Mon`, `Tue`, `Wed`, `Thu`, `Fri`, `Sat`, `Sun`. |
| `hours` | `HH:MM-HH:MM` in local time, the start included and the end not. A later start, as in `22:00-06:00`, runs past midnight; `days` still means the day it is at the click. |

The first rule whose conditions all hold wins; a rule without conditions
always matches. `browser` and `profile` are the names the panel shows, in
any case. An app's bundle id is the surest of its names and comes from
`osascript -e 'id of app "Slack"'`. A rule with `app` never matches when
macOS does not say who sent the link, and never on Linux, where nothing
says it.

The panel shows as usual when no rule matches, or when the matching rule
names no row or a name that two rows share (later rules are not tried). On
macOS, if the browser then fails to open the link, no panel follows: Safari
opens a profile's link outside the profile and says so, other browsers lose
it.

To get the panel although a rule matches, hold Option on macOS until it
appears, then let go: while Option is down the panel only takes clicks. On
Linux hold Alt as you click. Only X11 reports it; on Wayland the rules
always apply.

Anything wrong in the file, such as an unknown key, turns every rule off.
To see why, or why a rule found no row and which rows there are to name,
run the app from a terminal. A matching rule opens the link, and no app
sent it, so rules with `app` stay out:

```sh
~/Applications/Doorman.app/Contents/MacOS/doorman https://example.com  # macOS
doorman https://example.com                                            # Linux
```

## Install on macOS

Each step below is one we hit setting it up; skipping one fails silently,
so the symptom of each is listed.

1. **Signing certificate**, once per Mac. Asks for your password.

   ```sh
   scripts/create-signing-cert.sh
   ```

   macOS ties permissions to the app's signature. Without this certificate
   the build is signed ad hoc, the signature changes on every rebuild, and
   every permission below has to be granted again.

2. **Build and install.**

   ```sh
   scripts/bundle-macos.sh
   cp -R target/Doorman.app ~/Applications/
   open ~/Applications/Doorman.app
   ```

   It has no window or Dock icon, so nothing seems to happen.

3. **Default browser.** Pick Doorman in System Settings > Desktop &
   Dock > Default web browser. That list may leave it out, since it is not
   signed by a registered developer; then set it from a terminal and accept
   the dialog:

   ```sh
   osascript -l JavaScript -e 'ObjC.import("CoreServices");
     const id = $("io.github.joaquinromera.Doorman");
     $.LSSetDefaultHandlerForURLScheme($("http"), id);
     $.LSSetDefaultHandlerForURLScheme($("https"), id);
     $.LSSetDefaultRoleHandlerForContentType($("public.html"), 0xFFFFFFFF, id)'
   ```

   Symptom if skipped: links open straight in Safari. To go back, pick
   another browser in that System Settings list.

4. **Accessibility**, for Safari profiles: System Settings > Privacy &
   Security > Accessibility, turn on Doorman, or add it with +. It
   reads Safari's File > New Window menu and clicks it. Symptom if skipped:
   only a plain Safari row, and the panel takes seconds while macOS asks.

5. **Automation**, for Safari profiles: allow Doorman to control
   System Events and Safari when asked, the first time you open a link in
   a Safari profile. System Events clicks the profile's menu item; Safari
   gets the link put into the new window, or a new tab of the profile's
   open window.

6. **Files & Folders**, for Chrome profiles: System Settings > Privacy &
   Security > Files & Folders, turn on Doorman's access to other
   apps' data. macOS 27 refuses it without asking. Symptom if skipped: each
   Chrome-family browser shows only "Default".

7. **Full Disk Access**, optional, for Safari profile symbols: System
   Settings > Privacy & Security > Full Disk Access, add Doorman with
   +. The + dialog opens /Applications; press ⌘⇧G and type ~/Applications.
   Safari keeps the symbols in its tabs database, which macOS shields even
   from the other-apps'-data permission and from sudo. Symptom if skipped:
   Safari rows show Safari's icon, nothing else changes.

If a permission seems on but does nothing, the entry belongs to an older
signature: remove Doorman from that list with -, and add it again.

## Install on Linux

Tried on Ubuntu 26.04 with i3 on X11. Other desktops and Wayland should
work but are untested.

1. **Get it**, one of two ways:

   - Prebuilt, for x86_64 with GTK 4.12+ and glibc 2.39+ (Ubuntu 24.04 or
     later): download `doorman-linux-x86_64.tar.gz` from the latest release
     that has it, then `tar -xzf doorman-linux-x86_64.tar.gz` and
     `cd doorman-linux-x86_64`.
   - From source: clone the repository, with Rust 1.92 or later and GTK's
     headers. On Ubuntu or Debian, `sudo apt install cargo libgtk-4-dev`.

2. **Install** into `~/.local/bin`, registered as a browser; from source,
   this builds first:

   ```sh
   scripts/install-linux.sh
   ```

3. **Default browser.**

   ```sh
   xdg-settings set default-web-browser io.github.joaquinromera.Doorman.desktop
   ```

   To go back, run the same with your browser's entry, such as
   `google-chrome.desktop`.

## Development

```sh
cargo test                       # unit, property, integration and latency
scripts/coverage.sh              # fails on untested lines; cargo-llvm-cov
scripts/mutants.sh               # fails on unchecked code; cargo-mutants
cargo deny check                 # advisories, licenses, sources; cargo-deny
# the rest is macOS only
scripts/bundle-macos.sh && scripts/bench-launch.py
```

`tests/latency.rs` fails when a step on the click-to-panel path passes its
budget. `scripts/bench-launch.py` opens links the way a click does and
prints each startup step, then median, p90 and worst click to panel; it
fails when the median passes `--budget-ms`, 300 by default. Each run pops
the panel up and takes keyboard focus for a moment. Move any `rules.json`
away first: a matching rule skips the panel, and the bench waits for it.

CI runs `tests/latency.rs` in release, apart from coverage, which would slow
it down. It also times picking Chrome until it asks for the page, headless,
and fails past 3 s: `cargo test --release --test open_latency -- --ignored`.
Safari, and whether a window comes forward, have to be checked by hand, with
your terminal's secure keyboard entry on.

To release, rename Unreleased in [CHANGELOG.md](CHANGELOG.md) to the new
version and date, and set that version in `Cargo.toml` and
`macos/Info.plist`. `Cargo.lock` records the version too: run
`cargo update --workspace`, which changes that line alone, and commit it
with the rest, or the release stops at its lock file check. Then push a `v`
tag such as `v0.2.0`. The release takes its notes from that section, and
carries the macOS app and a Linux build.

The tests in `properties` modules state what holds for any input, such as
"a saved order comes back however the rows are found", and proptest tries
each on 256 inputs it makes up, then shrinks a failure to the smallest
input that still fails. `PROPTEST_CASES=10000 cargo test` tries more.
Failing cases are kept in `proptest-regressions/` and tried first from
then on: commit them. When one fails, fix the code, or, if such input
never reaches it, leave it out of the generator and say why there.

On Linux the window tests need a display: `scripts/headless.sh cargo test`
gives them a hidden one, using weston. On Windows, run the scripts from Git
Bash, as CI does. CI requires every measured line to be tested; the macOS
panel and Safari's menu are not measured.

`cargo deny check` holds the crates in `Cargo.lock` to `deny.toml`: no
known advisory or yanked release, only the licenses listed, nothing from a
git repository or another registry. A crate kept at a local path is not
looked at. CI runs it when a manifest, the lock file or the policy
changes, and every Monday, since advisories come out with nothing changing
here. When one fails it, `cargo update -p <crate>` to a fixed release
usually clears it; if there is none, or the advisory does not reach
Doorman, add it to `ignore` in `deny.toml` with the reason. CI also stops
when `Cargo.toml` has moved on without `Cargo.lock`: build once and commit
the lock file.

`scripts/mutants.sh` changes the code in one small way at a time, such as
`<` into `<=` or a function returning an empty list, and runs the tests.
Coverage says a line ran; this says whether any test would notice it
going wrong. A change no test notices is a missed mutant, listed in
`mutants.out/missed.txt`. CI tries the mutants in the lines a pull
request changes, on macOS, Linux and Windows; `scripts/mutants.sh -j 4`
tries them all, in five to ten minutes. A pull request that only weakens
a test changes no line with mutants in it, so only the full run catches
that.

When a mutant is missed, write the test that would have failed. If the
mutant behaves exactly like the original, so that no test could tell
them apart, or only differs where the tests cannot run, such as X11 for
tests run under Wayland, add it to `exclude_re` in `.cargo/mutants.toml`
with the reason. The script leaves out the files the platform does not
build, and on macOS the panel and Safari's menu, as coverage does.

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
