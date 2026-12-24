//! The macOS app: takes the links Launch Services hands to the default
//! browser, opens each by rule or shows a picker for it, in turn, and quits
//! when none are left. It stays until the browser of each rule has the link:
//! one that fails to open it gets the picker after all.

use super::{link::Link, main_thread, picker::Picker, quit, sender};
use doorman::{choice::Choice, launch, rules::Sender, timing};
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, rc::Retained,
    runtime::ProtocolObject,
};
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy, NSApplicationDelegate};
use objc2_foundation::{NSArray, NSNotification, NSObject, NSObjectProtocol, NSURL};
use std::{
    cell::{Cell, RefCell},
    collections::VecDeque,
    thread::JoinHandle,
};

#[derive(Default)]
pub struct Links {
    /// The search started at launch, for the first link.
    early_choices: RefCell<Option<JoinHandle<Vec<Choice>>>>,
    waiting: RefCell<VecDeque<Link>>,
    picking: Cell<bool>,
    /// How many links a rule sent to a browser, with no word yet of whether
    /// they got there.
    opening: Cell<usize>,
    /// Kept until the app quits, so none is freed while its panel calls it.
    pickers: RefCell<Vec<Retained<Picker>>>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "DoormanDelegate"]
    #[ivars = Links]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}

    unsafe impl NSApplicationDelegate for Delegate {
        #[unsafe(method(applicationWillFinishLaunching:))]
        fn will_finish_launching(&self, _notification: &NSNotification) {
            timing::mark("will finish launching");
        }

        // Lets `doorman <url>` try the picker from a terminal.
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn did_finish_launching(&self, _notification: &NSNotification) {
            self.take_links(std::env::args().skip(1), None);
        }

        #[unsafe(method(application:openURLs:))]
        fn open_urls(&self, _app: &NSApplication, urls: &NSArray<NSURL>) {
            timing::mark("link received");
            // Only readable now, while the event that brought the links is current.
            let sender = sender::current();
            let urls = urls.iter().filter_map(|url| url.absoluteString());
            self.take_links(urls.map(|url| url.to_string()), sender);
        }
    }
);

impl Delegate {
    fn new(early_choices: JoinHandle<Vec<Choice>>, mtm: MainThreadMarker) -> Retained<Self> {
        let early_choices = RefCell::new(Some(early_choices));
        let this = Self::alloc(mtm).set_ivars(Links {
            early_choices,
            ..Links::default()
        });
        unsafe { msg_send![super(this), init] }
    }

    /// The browsers and profiles found at launch for the first link, found
    /// again for later ones so they see profiles added since.
    fn choices(&self) -> Vec<Choice> {
        let early = self
            .ivars()
            .early_choices
            .take()
            .and_then(|search| search.join().ok());
        early.unwrap_or_else(doorman::all_choices)
    }

    /// Queue the links that can be browsed and, unless a picker is up, work
    /// through them.
    fn take_links(&self, urls: impl Iterator<Item = String>, sender: Option<Sender>) {
        let mut waiting = self.ivars().waiting.borrow_mut();
        let browsable = urls.filter(|url| launch::is_browsable(url));
        waiting.extend(browsable.map(|url| Link::arriving(url, sender.clone())));
        let has_links = !waiting.is_empty();
        drop(waiting);
        if has_links && !self.ivars().picking.get() {
            // They end the wait an earlier link left, and leave one of their
            // own: more may be queued behind, and quitting while one is
            // handled would drop them.
            quit::cancel(self.mtm());
            self.work_through_waiting_links(quit::when_idle);
        }
    }

    /// Open the waiting links as the rules say, up to one that needs the
    /// picker, and show it; `quit` when none is left.
    fn work_through_waiting_links(&self, quit: fn(MainThreadMarker)) {
        // Found once: nothing changes between links opened back to back.
        let mut found = None;
        while let Some(link) = self.next_link() {
            let choices = found.take().unwrap_or_else(|| self.choices());
            timing::mark("choices found");
            if !self.opened_by_rule(&link, &choices) {
                return self.show_picker(&link.url, choices);
            }
            found = Some(choices);
        }
        // One still on its way may need the picker yet: its end quits.
        if self.ivars().opening.get() == 0 {
            quit(self.mtm());
        }
    }

    /// Open `link` as the rules say, and stay to hear whether its browser
    /// got it. False when the picker has to ask.
    fn opened_by_rule(&self, link: &Link, choices: &[Choice]) -> bool {
        let (delegate, url) = (self.retain(), link.url.clone());
        let on_end = move |ended| delegate.opening_ended(url, ended);
        let opened = link.opened_by_rule(choices, main_thread::relay(on_end, self.mtm()));
        let opening = &self.ivars().opening;
        opening.set(opening.get() + usize::from(opened));
        opened
    }

    /// The program a rule started for `url` has ended. A link it failed to
    /// hand over gets the picker after all, before those that came later.
    fn opening_ended(&self, url: String, ended: Result<(), String>) {
        let links = self.ivars();
        links.opening.set(links.opening.get() - 1);
        if let Err(why) = ended {
            eprintln!("doorman: {why}");
            let asking = Link::for_the_picker(url);
            links.waiting.borrow_mut().push_front(asking);
        }
        // A picker that is up works through the links when it is done.
        if !links.picking.get() {
            self.work_through_waiting_links(quit::when_idle);
        }
    }

    fn next_link(&self) -> Option<Link> {
        self.ivars().waiting.borrow_mut().pop_front()
    }

    fn show_picker(&self, url: &str, choices: Vec<Choice>) {
        self.ivars().picking.set(true);
        let delegate = self.retain();
        let on_finish = Box::new(move || delegate.picker_finished());
        let picker = Picker::show(url, choices, on_finish, self.mtm());
        timing::mark("panel shown");
        self.ivars().pickers.borrow_mut().push(picker);
    }

    fn picker_finished(&self) {
        self.ivars().picking.set(false);
        // Links that came while the picker was up are in the queue by now.
        self.work_through_waiting_links(quit::now);
    }
}

/// Run the app; Launch Services starts it for each link and it quits after.
/// `early_choices` is the browser search already under way.
pub fn run(early_choices: JoinHandle<Vec<Choice>>) {
    let mtm = MainThreadMarker::new().expect("Doorman must start on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    let delegate = Delegate::new(early_choices, mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.run();
}
