//! Lets a finger drag a row by its handle when there are more rows than
//! show.
//!
//! A `gtk::ScrolledWindow` hears a touch before the widgets inside it do.
//! Once the finger has moved as far as starts a drag, it takes the touch to
//! scroll, and the drag source of the list never starts. So the rows do not
//! follow a finger that came down on a handle. A mouse is not affected.

use super::drag;
use gtk::prelude::*;

/// Keep the rows of `list` from following a finger that is on a handle,
/// until it is lifted or drags the row.
pub fn hold_rows_under_handles(list: &gtk::ListBox) {
    list.add_controller(finger_on(list));
}

/// Hears where a finger comes down and when it is gone. It claims no touch,
/// so the drag, a tap and scrolling go on as they would.
fn finger_on(list: &gtk::ListBox) -> gtk::GestureDrag {
    let finger = gtk::GestureDrag::new();
    finger.set_touch_only(true);
    // Ahead of the handle, which keeps the end of a tap to itself.
    finger.set_propagation_phase(gtk::PropagationPhase::Capture);
    let held = list.downgrade();
    finger.connect_drag_begin(move |_, x, y| {
        held.upgrade().iter().for_each(|list| {
            follow_a_finger(list, drag::grabbed(list, x, y).is_none());
        });
    });
    let held = list.downgrade();
    finger.connect_drag_end(move |_, _, _| {
        held.upgrade().iter().for_each(|l| follow_a_finger(l, true));
    });
    finger
}

/// Whether the rows scroll with a finger that moves over them.
fn follow_a_finger(list: &gtk::ListBox, follow: bool) {
    let rows = list.ancestor(gtk::ScrolledWindow::static_type());
    let rows = rows.and_downcast::<gtk::ScrolledWindow>();
    rows.iter().for_each(|r| r.set_kinetic_scrolling(follow));
}
