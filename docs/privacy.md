# Privacy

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
Sharing the whole screen in Google Meet on Safari leaves it out.
Developers report that apps calling ScreenCaptureKit themselves can still
capture such windows since macOS 15, so check before relying on it in Zoom,
Teams, Slack, Chrome or a screen recorder. Sharing a single window or app never shows it, since the
panel is another app's window. On Linux nothing hides it from capture.
