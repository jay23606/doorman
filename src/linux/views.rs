//! The window of one picker: a search field, the link being opened, a line,
//! then the rows, which scroll when the screen has no room for them all.

use super::{height_limit, scrolled_rows};
use gtk::{pango, prelude::*};

const WIDTH: i32 = 600;

pub fn window(app: &gtk::Application, content: &gtk::Box) -> gtk::ApplicationWindow {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Doorman")
        .decorated(false)
        .resizable(false)
        .child(content)
        .build();
    window.set_transient_for(Some(&unseen_parent()));
    window
}

/// Tiling window managers such as i3 float a window that has a parent, and
/// would otherwise stretch the picker over the screen.
fn unseen_parent() -> gtk::Window {
    let parent = gtk::Window::new();
    // The parent needs a surface to be named, but is never shown.
    WidgetExt::realize(&parent);
    parent
}

pub fn content(search: &gtk::Entry, url: &str, rows: &gtk::ListBox) -> gtk::Box {
    let content = gtk::Box::new(gtk::Orientation::Vertical, 10);
    content.add_css_class("picker");
    content.set_width_request(WIDTH);
    content.append(search);
    content.append(&link_label(url));
    content.append(&gtk::Separator::new(gtk::Orientation::Horizontal));
    let rows = scrolled_rows::scrolled(rows);
    content.append(&rows);
    height_limit::fit_to_screen(&content, &rows);
    content
}

pub fn search_entry() -> gtk::Entry {
    let search = gtk::Entry::builder().placeholder_text("Open with…").build();
    search.set_icon_from_icon_name(
        gtk::EntryIconPosition::Primary,
        Some("system-search-symbolic"),
    );
    search.add_css_class("search");
    search
}

/// The link, shortened in the middle so both its site and its end show.
fn link_label(url: &str) -> gtk::Label {
    let link = gtk::Label::new(Some(url));
    link.set_ellipsize(pango::EllipsizeMode::Middle);
    link.set_max_width_chars(60);
    link.set_xalign(0.0);
    link.add_css_class("link");
    link
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linux::testing::application;

    #[gtk::test]
    fn gives_the_window_a_parent_that_is_never_shown() {
        let window = window(
            &application(),
            &gtk::Box::new(gtk::Orientation::Vertical, 0),
        );
        let parent = window.transient_for().expect("a parent");
        assert!(parent.is_realized() && !parent.is_visible());
        window.destroy();
    }

    #[gtk::test]
    fn shows_the_search_field_then_the_link_then_the_rows() {
        let (search, rows) = (search_entry(), gtk::ListBox::new());
        let url = "https://example.com/a/long/path";
        let content = content(&search, url, &rows);
        let children: Vec<_> =
            std::iter::successors(content.first_child(), |w| w.next_sibling()).collect();
        assert_eq!(children.len(), 4);
        assert_eq!(children[0], search.clone().upcast::<gtk::Widget>());
        let link = children[1].downcast_ref::<gtk::Label>().expect("the link");
        assert_eq!(link.text(), url);
        assert_eq!(link.ellipsize(), pango::EllipsizeMode::Middle);
        assert!(children[3].is::<gtk::ScrolledWindow>());
        assert!(rows.is_ancestor(&children[3]));
    }

    #[gtk::test]
    fn asks_in_the_search_field_what_to_open_the_link_with() {
        let search = search_entry();
        assert_eq!(search.placeholder_text().as_deref(), Some("Open with…"));
        let icon = search.icon_name(gtk::EntryIconPosition::Primary);
        assert_eq!(icon.as_deref(), Some("system-search-symbolic"));
    }
}
