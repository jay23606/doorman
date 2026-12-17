//! Which app sent the link being opened, as the Apple event carrying it says.

use doorman::rules::Sender;
use objc2::{msg_send, rc::Retained};
use objc2_app_kit::NSRunningApplication;
use objc2_foundation::{NSAppleEventDescriptor, NSAppleEventManager, NSString};
use std::path::Path;

/// keySenderPIDAttr.
const SENDER_PID: u32 = u32::from_be_bytes(*b"spid");

/// The sender of the Apple event being handled, so only right while handling
/// one. None outside of that, or when the process is not an app.
pub fn current() -> Option<Sender> {
    let event = NSAppleEventManager::sharedAppleEventManager().currentAppleEvent()?;
    app_with_pid(pid_in(&event)?)
}

fn pid_in(event: &NSAppleEventDescriptor) -> Option<i32> {
    // The typed method needs another crate for the keyword's type.
    let pid: Option<Retained<NSAppleEventDescriptor>> =
        unsafe { msg_send![event, attributeDescriptorForKeyword: SENDER_PID] };
    Some(pid?.int32Value())
}

fn app_with_pid(pid: i32) -> Option<Sender> {
    let app = NSRunningApplication::runningApplicationWithProcessIdentifier(pid)?;
    Some(sender(&app))
}

/// `app` under its bundle id, the name it shows and its file's name.
fn sender(app: &NSRunningApplication) -> Sender {
    let text = |name: Retained<NSString>| name.to_string();
    let bundle = app.bundleURL().and_then(|url| url.path()).map(text);
    let names = [
        app.bundleIdentifier().map(text),
        app.localizedName().map(text),
        bundle.and_then(|path| file_name(&path)),
    ];
    let names = names.into_iter().flatten().collect();
    Sender { names }
}

/// "WhatsApp" for /Applications/WhatsApp.app. The name an app shows can
/// differ from it, or start with a mark nobody sees or types.
fn file_name(bundle: &str) -> Option<String> {
    let name = Path::new(bundle).file_stem()?;
    Some(name.to_string_lossy().into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Also checks that the message sent by hand has the types the system
    // expects, which debug builds verify.
    #[test]
    fn finds_no_sender_without_an_event_carrying_one() {
        assert_eq!(pid_in(&NSAppleEventDescriptor::nullDescriptor()), None);
        assert!(current().is_none());
    }

    #[test]
    fn finds_no_app_for_a_pid_no_process_has() {
        assert!(app_with_pid(-1).is_none());
    }

    #[test]
    fn names_an_app_after_its_file_without_the_extension() {
        let name = file_name("/Applications/Visual Studio Code.app");
        assert_eq!(name.as_deref(), Some("Visual Studio Code"));
        assert_eq!(file_name("/"), None);
    }
}
