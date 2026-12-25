//! Stand-ins the GTK tests share. They need a display: see scripts/headless.sh.

use doorman::choice::{Choice, Picture, Target};
use gtk::{gdk, gio, glib, prelude::*};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
    thread,
    time::{Duration, Instant},
};

pub fn choice(title: &str, picture: Option<Picture>) -> Choice {
    let (program, args) = ("/usr/bin/true".into(), vec![]);
    Choice {
        browser: "Chrome".into(),
        profile: Some(title.into()),
        app: "/usr/bin/google-chrome-stable".into(),
        picture,
        target: Target::Run { program, args },
        id: format!("Chrome profile {title}"),
    }
}

/// An empty row `height` pixels tall.
pub fn row_as_tall_as(height: i32) -> gtk::ListBoxRow {
    // Without the theme's padding, which would add to the height.
    let row = gtk::ListBoxRow::builder().css_name("plain-row");
    row.height_request(height).build()
}

/// A started application of its own, apart from any Doorman running.
pub fn application() -> gtk::Application {
    // GTK exports each application once per name in a process.
    static STARTED: AtomicUsize = AtomicUsize::new(0);
    let id = STARTED.fetch_add(1, Ordering::Relaxed);
    let id = format!("io.github.joaquinromera.Doorman.Test{id}");
    let app = gtk::Application::builder().application_id(id);
    let app = app.flags(gio::ApplicationFlags::NON_UNIQUE).build();
    app.register(gio::Cancellable::NONE).unwrap();
    app
}

/// A one-pixel picture on disk.
pub fn png(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("doorman-{name}-{}.png", std::process::id()));
    let pixel = glib::Bytes::from_static(&[0, 0, 0, 255]);
    let texture = gdk::MemoryTexture::new(1, 1, gdk::MemoryFormat::R8g8b8a8, &pixel, 4);
    texture.save_to_png(&path).unwrap();
    path
}

/// Run GTK's main loop until `widget` has been laid out.
pub fn wait_for_layout(widget: &impl IsA<gtk::Widget>) {
    let name = widget.type_().name();
    // Waiting would only make every test that gets here slow to fail.
    assert!(widget.root().is_some(), "{name} is in no window");
    wait_until(&format!("{name} is laid out"), || {
        widget.as_ref().width() > 0
    });
}

/// Run GTK's main loop until `done`, which `what` puts in words. Fails after
/// a few seconds, rather than wait forever for what never happens.
pub fn wait_until(what: &str, done: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    let context = glib::MainContext::default();
    while !done() {
        assert!(Instant::now() < deadline, "never happened: {what}");
        if !context.iteration(false) {
            thread::sleep(Duration::from_millis(1));
        }
    }
}

/// The text of every label inside `widget`, top to bottom.
pub fn texts(widget: &gtk::Widget) -> Vec<String> {
    if let Some(label) = widget.downcast_ref::<gtk::Label>() {
        return vec![label.text().into()];
    }
    let children = std::iter::successors(widget.first_child(), |w| w.next_sibling());
    children.flat_map(|child| texts(&child)).collect()
}
