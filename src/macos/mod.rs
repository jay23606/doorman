//! The macOS front end: a Spotlight-like panel that pops up for each link.

mod app;
mod avatar;
mod drag;
mod lifted;
mod link;
mod panel;
mod picker;
mod quit;
mod row;
mod rows;
mod sender;
mod views;

pub use app::run;
