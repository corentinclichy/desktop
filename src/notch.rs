//! New mail at the notch: on a Mac whose screen has one, a black panel grows out of it with
//! the sender, the subject and the message's first words, the same buttons as the system's
//! notification, and a sign-in code to copy when the message gives one. It tucks itself
//! away after a few seconds, held while the pointer is over it.
//!
//! It stands in for the system's banner, never beside it: the notification still goes to
//! Notification Center, without a banner (`notify::show_quietly`). Where there is no notch
//! (another Mac, the lid closed) and while a screen reader listens, `tell` says no and the
//! banner shows as always.
//!
//! The window is as large as the open panel from the start and never moves or changes size:
//! only what it draws does. It takes no clicks outside the panel (`Notch::follow_pointer`),
//! so the menu bar under it stays usable.

use nimbra_core::notifying::NewMail;

#[cfg(target_os = "macos")]
pub(super) use mac::{enabled, set_enabled, supported, tell};

/// Shows new mail at the notch. Whether it did: there is none here.
#[cfg(not(target_os = "macos"))]
pub(super) fn tell(
    _settings: &crate::settings::Settings,
    _account: &str,
    _news: &NewMail,
    _faces: &[Option<Vec<u8>>],
    _cx: &mut gpui::App,
) -> bool {
    false
}

#[cfg(target_os = "macos")]
mod mac {
    use std::cell::{Cell, RefCell};
    use std::collections::VecDeque;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use gpui::{
        App, AppContext as _, Bounds, Context, Div, FontWeight, InteractiveElement as _,
        IntoElement, ParentElement as _, Render, Role, SharedString,
        StatefulInteractiveElement as _, Styled as _, Window, WindowHandle, div, point,
        prelude::FluentBuilder as _, px, size,
    };
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};

    use super::NewMail;
    use crate::a11y::Accessible as _;
    use crate::app::pictures::{AvatarImage, face_of};
    use crate::appkit::{NSPoint, NSRect, ns_window};
    use crate::integration::{Event, NoteAction, post};
    use crate::theme::Tone;
    use crate::theme::c;
    use crate::ui::{OwnPress as _, dp, icon};

    /// The open panel's width, and the room its window keeps on each side and below for the
    /// curves that join it to the screen's edge and for the spring going past its end.
    const WIDTH: f32 = 420.;
    const ROOM: f32 = 24.;
    /// Below the notch: the lines about the message, the row of buttons under them, and the
    /// room left under those.
    const LINES: f32 = 62.;
    const BUTTONS: f32 = 34.;
    const FOOT: f32 = 16.;
    const EDGE: f32 = 18.;
    /// How wide the curve on each side is, once open.
    const EAR: f32 = 10.;

    /// How far open the panel is when its words fit: they come from there on, and are gone
    /// again before it closes, so none is ever cut off by its edge.
    const ROOM_FOR_WORDS: f32 = 0.86;

    const OPENING: Duration = Duration::from_millis(620);
    const CLOSING: Duration = Duration::from_millis(280);
    const SHOWN: Duration = Duration::from_secs(6);
    /// What is left at least once the pointer leaves the panel.
    const AFTER_LEAVING: Duration = Duration::from_secs(2);
    const LOOK: Duration = Duration::from_millis(33);

    thread_local! {
        static OPEN: RefCell<Option<WindowHandle<Notch>>> = const { RefCell::new(None) };
        static ENABLED: Cell<Option<bool>> = const { Cell::new(None) };
    }

    /// The choice, only the desktop app's: kept in `notch.json` in the data folder.
    #[derive(Default, serde::Serialize, serde::Deserialize)]
    #[serde(default)]
    struct Prefs {
        new_mail: bool,
    }

    fn prefs_path() -> Option<std::path::PathBuf> {
        crate::folders::data_file("notch.json").filter(|_| crate::window_frame::kept())
    }

    /// Whether new mail shows at the notch (Settings › Notifications). Off until turned on.
    pub(crate) fn enabled() -> bool {
        if let Some(on) = ENABLED.get() {
            return on;
        }
        let on = std::env::var("NIMBRA_SCREEN").is_ok_and(|screen| screen.starts_with("notch"))
            || prefs_path()
                .and_then(|path| std::fs::read(path).ok())
                .and_then(|bytes| serde_json::from_slice::<Prefs>(&bytes).ok())
                .is_some_and(|prefs| prefs.new_mail);
        ENABLED.set(Some(on));
        on
    }

    pub(crate) fn set_enabled(on: bool) {
        ENABLED.set(Some(on));
        let Some(path) = prefs_path() else {
            return;
        };
        std::thread::spawn(move || {
            let written = serde_json::to_vec(&Prefs { new_mail: on })
                .map_err(std::io::Error::other)
                .and_then(|json| crate::folders::write_whole(&path, &json));
            if written.is_err() {
                eprintln!("nimbra: could not save the notch's preference");
            }
        });
    }

    /// Whether one of the screens has a notch now.
    pub(crate) fn supported() -> bool {
        Place::find().is_some()
    }

    /// The screen with a notch, as AppKit gives it, and the notch's size on it.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Place {
        display: u32,
        screen: NSRect,
        middle: f32,
        notch: (f32, f32),
    }

    impl Place {
        fn find() -> Option<Self> {
            // SAFETY: main thread; getters on the live screens AppKit lists. The areas
            // beside the notch are there since macOS 12, the oldest Nimbra runs on, and
            // empty on a screen without one.
            unsafe {
                let screens: *mut AnyObject = msg_send![class!(NSScreen), screens];
                let count: usize = msg_send![screens, count];
                (0..count).find_map(|i| {
                    let screen: *mut AnyObject = msg_send![screens, objectAtIndex: i];
                    let frame: NSRect = msg_send![screen, frame];
                    let left: NSRect = msg_send![screen, auxiliaryTopLeftArea];
                    let right: NSRect = msg_send![screen, auxiliaryTopRightArea];
                    let (middle, notch) = between(frame, left, right)?;
                    let about: *mut AnyObject = msg_send![screen, deviceDescription];
                    let key: *mut AnyObject = msg_send![class!(NSString),
                        stringWithUTF8String: c"NSScreenNumber".as_ptr()];
                    let number: *mut AnyObject = msg_send![about, objectForKey: key];
                    if number.is_null() {
                        return None;
                    }
                    Some(Place {
                        display: msg_send![number, unsignedIntValue],
                        screen: frame,
                        middle,
                        notch,
                    })
                })
            }
        }
    }

    /// The notch between the two areas beside it: its middle from the screen's left edge,
    /// and its size. None where there is none.
    fn between(screen: NSRect, left: NSRect, right: NSRect) -> Option<(f32, (f32, f32))> {
        let from = left.origin.x + left.size.width - screen.origin.x;
        let to = right.origin.x - screen.origin.x;
        let height = left.size.height.max(right.size.height);
        (left.size.width > 0. && right.size.width > 0. && to > from && height > 0.).then_some((
            ((from + to) / 2.) as f32,
            ((to - from) as f32, height as f32),
        ))
    }

    /// One new message, as the panel shows it.
    #[derive(Clone)]
    struct Arrival {
        account: String,
        thread: String,
        sender: SharedString,
        subject: SharedString,
        snippet: SharedString,
        code: Option<SharedString>,
        picture: Option<Arc<gpui::Image>>,
        tone: Tone,
        initials: String,
    }

    impl Arrival {
        fn of(account: &str, mail: &crate::mail::Summary, face: Option<&[u8]>) -> Self {
            let opening = crate::rich::from_text(vec![mail.snippet.clone()]);
            Arrival {
                account: account.to_string(),
                thread: mail.id.clone(),
                sender: mail.sender.clone().into(),
                subject: mail.subject.clone().into(),
                snippet: mail.snippet.clone().into(),
                code: crate::codes::code(&mail.subject, &opening).map(Into::into),
                picture: face.and_then(picture),
                tone: crate::data::tone_of(&mail.sender_address, &mail.sender),
                initials: crate::data::initials(&mail.sender),
            }
        }
    }

    fn picture(bytes: &[u8]) -> Option<Arc<gpui::Image>> {
        let format = match bytes {
            [0x89, b'P', b'N', b'G', ..] => gpui::ImageFormat::Png,
            [0xff, 0xd8, ..] => gpui::ImageFormat::Jpeg,
            [b'G', b'I', b'F', ..] => gpui::ImageFormat::Gif,
            _ => return None,
        };
        Some(Arc::new(gpui::Image::from_bytes(format, bytes.to_vec())))
    }

    /// Shows an account's new mail at the notch, after what it shows already. Whether it
    /// did: the caller shows the system's banner otherwise.
    pub(crate) fn tell(
        settings: &crate::settings::Settings,
        account: &str,
        news: &NewMail,
        faces: &[Option<Vec<u8>>],
        cx: &mut App,
    ) -> bool {
        if !enabled() || !settings.notifies_account(account) || crate::a11y::listening() {
            return false;
        }
        let arrivals: Vec<Arrival> = news
            .named
            .iter()
            .zip(faces)
            .map(|(mail, face)| Arrival::of(account, mail, face.as_deref()))
            .collect();
        !arrivals.is_empty() && Place::find().is_some_and(|place| show(place, arrivals, cx))
    }

    fn show(place: Place, arrivals: Vec<Arrival>, cx: &mut App) -> bool {
        let open = OPEN.with_borrow(|open| *open);
        let mut waiting = Some(arrivals);
        if let Some(open) = open {
            let joined = open.update(cx, |notch, _, cx| {
                if notch.place == place && notch.phase != Phase::Closing {
                    notch.queue.extend(waiting.take().into_iter().flatten());
                    cx.notify();
                }
            });
            if joined.is_ok() && waiting.is_none() {
                return true;
            }
        }
        let Some(display) = cx
            .displays()
            .into_iter()
            .map(|display| display.id())
            .find(|id| u64::from(*id) == u64::from(place.display))
        else {
            return false;
        };
        let (width, height) = (
            WIDTH + 2. * ROOM,
            place.notch.1 + LINES + BUTTONS + FOOT + ROOM,
        );
        let left = place.middle - width / 2.;
        let bounds = Bounds::new(point(px(left), px(0.)), size(px(width), px(height)));
        let queue: VecDeque<Arrival> = waiting.into_iter().flatten().collect();
        let opened = crate::popup::open(cx, bounds, Some(display), false, false, |window, cx| {
            over_the_menu_bar(window, place, left);
            cx.new(|cx| Notch::new(place, queue, window, cx))
        });
        match opened {
            Ok(handle) => {
                OPEN.with_borrow_mut(|open| *open = Some(handle));
                true
            }
            Err(_) => false,
        }
    }

    /// Puts the panel's window at the very top of the screen, above the menu bar, on every
    /// desktop and over apps in full screen.
    fn over_the_menu_bar(window: &Window, place: Place, left: f32) {
        // NSWindowCollectionBehavior: CanJoinAllSpaces, Stationary, IgnoresCycle and
        // FullScreenAuxiliary.
        const EVERYWHERE: usize = 1 | 1 << 4 | 1 << 6 | 1 << 8;
        // NSWindowStyleMaskNonactivatingPanel alone: AppKit keeps a titled window below the
        // menu bar.
        const BARE_PANEL: usize = 1 << 7;
        let Some(ns_window) = ns_window(window) else {
            return;
        };
        let top_left = NSPoint {
            x: place.screen.origin.x + f64::from(left),
            y: place.screen.origin.y + place.screen.size.height,
        };
        // SAFETY: main thread, a live NSWindow.
        unsafe {
            let _: () = msg_send![ns_window, setStyleMask: BARE_PANEL];
            let _: () = msg_send![ns_window, setCollectionBehavior: EVERYWHERE];
            let _: () = msg_send![ns_window, setIgnoresMouseEvents: true];
            let _: () = msg_send![ns_window, setFrameTopLeftPoint: top_left];
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Phase {
        Opening,
        Closing,
    }

    struct Notch {
        place: Place,
        queue: VecDeque<Arrival>,
        phase: Phase,
        since: Instant,
        /// Its first frame was drawn. Its time starts there: making the window takes a few
        /// frames, which would be missing from the start of the animation.
        drawn: bool,
        /// How much longer it stays, counted only while the pointer is elsewhere.
        left: Duration,
        over: bool,
        copied: bool,
    }

    impl Notch {
        fn new(
            place: Place,
            queue: VecDeque<Arrival>,
            window: &mut Window,
            cx: &mut Context<Self>,
        ) -> Self {
            cx.spawn_in(window, async move |this, cx| {
                loop {
                    cx.background_executor().timer(LOOK).await;
                    let going = this.update_in(cx, |this, window, cx| this.look(window, cx));
                    if !matches!(going, Ok(true)) {
                        break;
                    }
                }
            })
            .detach();
            Notch {
                place,
                queue,
                phase: Phase::Opening,
                since: Instant::now(),
                drawn: false,
                left: SHOWN,
                over: false,
                copied: false,
            }
        }

        /// Every `LOOK`: follows the pointer, and puts the panel away in time. Whether the
        /// window is still there.
        fn look(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
            self.follow_pointer(window, cx);
            match self.phase {
                Phase::Closing if self.since.elapsed() >= CLOSING => {
                    window.remove_window();
                    return false;
                }
                Phase::Closing => {}
                Phase::Opening if self.over => {}
                Phase::Opening => {
                    self.left = self.left.saturating_sub(LOOK);
                    if self.left.is_zero() {
                        self.close(cx);
                    }
                }
            }
            true
        }

        /// The panel takes the mouse only where it is drawn: elsewhere in its window, clicks
        /// go to the menu bar under it.
        fn follow_pointer(&mut self, window: &Window, cx: &mut Context<Self>) {
            let (x, y) = crate::blur::screen_pointer();
            let from_middle = x as f32 - self.place.screen.origin.x as f32 - self.place.middle;
            let from_top = (self.place.screen.origin.y + self.place.screen.size.height - y) as f32;
            let over = self.phase == Phase::Opening
                && from_middle.abs() <= WIDTH / 2.
                && (0. ..=self.height()).contains(&from_top);
            if over == self.over {
                return;
            }
            self.over = over;
            if !over {
                self.left = self.left.max(AFTER_LEAVING);
            }
            if let Some(ns_window) = ns_window(window) {
                // SAFETY: main thread, a live NSWindow.
                unsafe {
                    let _: () = msg_send![ns_window, setIgnoresMouseEvents: !over];
                }
            }
            cx.notify();
        }

        fn close(&mut self, cx: &mut Context<Self>) {
            if self.phase != Phase::Closing {
                self.phase = Phase::Closing;
                self.since = Instant::now();
                cx.notify();
            }
        }

        /// Answers for the message shown as its notification would be, then shows the next.
        fn answer(&mut self, action: NoteAction, cx: &mut Context<Self>) {
            if self.phase == Phase::Closing {
                return;
            }
            let Some(shown) = self.queue.front().cloned() else {
                return;
            };
            post(Event::Notification {
                account: Some(shown.account),
                thread: shown.thread,
                action,
            });
            if action == NoteAction::Open || self.queue.len() == 1 {
                self.close(cx);
            } else {
                self.queue.pop_front();
                self.copied = false;
                self.left = SHOWN;
                cx.notify();
            }
        }

        fn copy(&mut self, code: &SharedString, cx: &mut Context<Self>) {
            cx.write_to_clipboard(gpui::ClipboardItem::new_string(code.to_string()));
            self.copied = true;
            self.left = AFTER_LEAVING;
            cx.notify();
        }

        fn has_buttons(&self) -> bool {
            self.queue.front().is_some_and(|mail| mail.code.is_some())
                || !crate::notify::buttons().is_empty()
        }

        fn height(&self) -> f32 {
            self.place.notch.1 + LINES + FOOT + if self.has_buttons() { BUTTONS } else { 0. }
        }

        /// How far open the panel is: 0 is the notch itself, 1 the whole panel.
        fn reach(&self) -> f32 {
            let part = |whole: Duration| {
                (self.since.elapsed().as_secs_f32() / whole.as_secs_f32()).clamp(0., 1.)
            };
            match self.phase {
                Phase::Opening if crate::system::reduces_motion() => 1.,
                Phase::Closing if crate::system::reduces_motion() => 0.,
                Phase::Opening => spring(part(OPENING)),
                Phase::Closing => 1. - smooth(part(CLOSING)),
            }
        }

        fn moving(&self) -> bool {
            let whole = match self.phase {
                Phase::Opening => OPENING,
                Phase::Closing => CLOSING,
            };
            self.since.elapsed() < whole
        }

        fn buttons(&self, mail: &Arrival, cx: &mut Context<Self>) -> Div {
            let row = div().flex().gap(dp(8.)).w_full();
            let pill = |id: &'static str, label: SharedString, strong: bool| {
                div()
                    .id(id)
                    .a11y_button(label.clone())
                    .own_press()
                    .cursor_pointer()
                    .flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .gap(dp(6.))
                    .h(dp(28.))
                    .rounded(dp(9.))
                    .text_size(dp(12.5))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(gpui::white())
                    .bg(c(0xffffff, if strong { 0.2 } else { 0.11 }))
                    .hover(|s| s.bg(c(0xffffff, 0.28)))
                    .child(label)
            };
            if let Some(code) = mail.code.clone() {
                let label = if self.copied {
                    t!("reading-copied")
                } else {
                    t!("reading-copy-code")
                };
                return row.child(
                    pill("notch-copy", label, true)
                        .on_click(cx.listener(move |this, _, _, cx| this.copy(&code, cx))),
                );
            }
            row.children(crate::notify::buttons().into_iter().map(|(id, label)| {
                let action = crate::notify::action_of(id);
                pill(id, label, false)
                    .on_click(cx.listener(move |this, _, _, cx| this.answer(action, cx)))
            }))
        }

        fn lines(&self, mail: &Arrival) -> Div {
            let line = |text: SharedString| div().w_full().truncate().child(text);
            let words = div().flex().flex_col().flex_1().min_w_0();
            let words = match &mail.code {
                Some(code) => words
                    .child(
                        line(mail.sender.clone())
                            .text_size(dp(12.5))
                            .line_height(dp(17.))
                            .text_color(c(0xffffff, 0.72)),
                    )
                    .child(
                        line(code.clone())
                            .font_family(crate::theme::MONO)
                            .text_size(dp(26.))
                            .line_height(dp(34.))
                            .font_weight(FontWeight::SEMIBOLD),
                    ),
                None => words
                    .child(
                        line(mail.sender.clone())
                            .text_size(dp(13.5))
                            .line_height(dp(18.))
                            .font_weight(FontWeight::SEMIBOLD),
                    )
                    .child(
                        line(mail.subject.clone())
                            .text_size(dp(13.))
                            .line_height(dp(18.))
                            .text_color(c(0xffffff, 0.92)),
                    )
                    .child(
                        line(mail.snippet.clone())
                            .text_size(dp(12.5))
                            .line_height(dp(18.))
                            .text_color(c(0xffffff, 0.62)),
                    ),
            };
            let face = face_of(
                mail.picture
                    .clone()
                    .map(|picture| (AvatarImage::Encoded(picture), None)),
                mail.tone,
                &mail.initials,
                40.,
            );
            div()
                .flex()
                .items_center()
                .gap(dp(12.))
                .w_full()
                .h(dp(LINES))
                .child(face)
                .child(words)
        }
    }

    impl Render for Notch {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            if !std::mem::replace(&mut self.drawn, true) {
                self.since = Instant::now();
            }
            if self.moving() {
                window.request_animation_frame();
            }
            let Some(mail) = self.queue.front().cloned() else {
                return div().into_any_element();
            };
            let reach = self.reach();
            let (notch_w, notch_h) = self.place.notch;
            let width = notch_w + (WIDTH - notch_w) * reach;
            let height = notch_h + (self.height() - notch_h) * reach;
            let shown = ((reach - ROOM_FOR_WORDS) / (1. - ROOM_FOR_WORDS)).clamp(0., 1.);
            let more = self.queue.len() - 1;
            div()
                .size_full()
                .relative()
                .font_family(crate::theme::SANS)
                .text_color(gpui::white())
                .child(ear(Side::Left, width, reach))
                .child(ear(Side::Right, width, reach))
                .child(
                    div()
                        .id("notch-panel")
                        .role(Role::Group)
                        .aria_label(mail.sender.clone())
                        .absolute()
                        .top_0()
                        .left(px(ROOM + (WIDTH - width) / 2.))
                        .w(px(width))
                        .h(px(height))
                        .overflow_hidden()
                        .rounded_b(px(10. + 14. * reach.clamp(0., 1.)))
                        .bg(gpui::black())
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| this.answer(NoteAction::Open, cx)))
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left(px((width - WIDTH) / 2.))
                                .w(px(WIDTH))
                                .h(px(self.height()))
                                .opacity(shown)
                                .when(more > 0, |panel| {
                                    panel.child(
                                        div()
                                            .absolute()
                                            .top_0()
                                            .right(px(EDGE))
                                            .h(px(notch_h))
                                            .flex()
                                            .items_center()
                                            .gap(dp(5.))
                                            .text_size(dp(12.))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(c(0xffffff, 0.72))
                                            .child(icon("mail", 13., c(0xffffff, 0.72)))
                                            .child(format!("+{more}")),
                                    )
                                })
                                .child(
                                    div()
                                        .absolute()
                                        .top(px(notch_h))
                                        .left(px(EDGE))
                                        .w(px(WIDTH - 2. * EDGE))
                                        .flex()
                                        .flex_col()
                                        .child(self.lines(&mail))
                                        .when(self.has_buttons(), |body| {
                                            body.child(self.buttons(&mail, cx).pt(dp(6.)))
                                        }),
                                ),
                        ),
                )
                .into_any_element()
        }
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Side {
        Left,
        Right,
    }

    /// The curve that joins a panel `width` wide to the screen's edge on one side, as the
    /// notch's own does: a black square with a round corner erased out of it (`erase`).
    fn ear(side: Side, width: f32, reach: f32) -> Div {
        let size = EAR * reach.clamp(0., 1.);
        let edge = ROOM + (WIDTH - width) / 2.;
        let from = |d: Div, at: f32| match side {
            Side::Left => d.left(px(at)),
            Side::Right => d.right(px(at)),
        };
        from(div().absolute().top_0(), edge - size)
            .size(px(size))
            .overflow_hidden()
            .bg(gpui::black())
            .child(
                from(div().absolute().top_0(), -2. * size)
                    .size(px(3. * size))
                    .child(crate::erase::rounded(size, gpui::black())),
            )
    }

    /// A spring from 0 to 1 over `t` (0 to 1), a little past its end on the way.
    fn spring(t: f32) -> f32 {
        if t >= 1. {
            return 1.;
        }
        let (damping, turn) = (8.4, 8.4);
        1. - (-damping * t).exp() * ((turn * t).cos() + damping / turn * (turn * t).sin())
    }

    fn smooth(t: f32) -> f32 {
        t * t * (3. - 2. * t)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_notch_is_what_the_areas_beside_it_leave() {
            let screen = NSRect::new(0., 0., 1512., 982.);
            let left = NSRect::new(0., 950., 663.5, 32.);
            let right = NSRect::new(848.5, 950., 663.5, 32.);
            assert_eq!(between(screen, left, right), Some((756., (185., 32.))));
            let second = NSRect::new(-1512., 0., 1512., 982.);
            let left = NSRect::new(-1512., 950., 663.5, 32.);
            let right = NSRect::new(-663.5, 950., 663.5, 32.);
            assert_eq!(between(second, left, right), Some((756., (185., 32.))));
        }

        fn arrival(thread: &str, snippet: &str) -> Arrival {
            let mail = crate::mail::Summary {
                id: thread.into(),
                sender: "Mira".into(),
                sender_address: "mira@example.com".into(),
                subject: "Your sign-in code".into(),
                snippet: snippet.into(),
                ..serde_json::from_str(SUMMARY).expect("an empty row")
            };
            Arrival::of("acc", &mail, None)
        }

        const SUMMARY: &str = r#"{"id":"","sender":"","subject":"","snippet":"","timestamp_ms":0,
            "message_count":1,"unread":true,"starred":false,"labels":[],"message_labels":[]}"#;

        fn opened(cx: &mut gpui::TestAppContext, threads: &[(&str, &str)]) -> WindowHandle<Notch> {
            let queue = threads.iter().map(|(id, text)| arrival(id, text)).collect();
            let place = Place {
                display: 1,
                screen: NSRect::new(0., 0., 1512., 982.),
                middle: 756.,
                notch: (185., 32.),
            };
            cx.add_window(|window, cx| Notch::new(place, queue, window, cx))
        }

        #[gpui::test]
        fn a_button_answers_for_the_message_shown_and_the_next_one_comes(
            cx: &mut gpui::TestAppContext,
        ) {
            let window = opened(cx, &[("one", "Hello"), ("two", "Hello again")]);
            window
                .update(cx, |notch, _, cx| {
                    notch.answer(NoteAction::MarkRead, cx);
                    assert_eq!(
                        notch.queue.front().map(|mail| mail.thread.as_str()),
                        Some("two")
                    );
                    assert_eq!(notch.phase, Phase::Opening);
                    notch.answer(NoteAction::Archive, cx);
                    assert_eq!(notch.phase, Phase::Closing);
                })
                .expect("the panel is open");
        }

        /// A click on a button is that button's alone: the panel under it, which opens the
        /// message, does not take it too.
        #[gpui::test]
        fn a_click_on_a_button_does_not_open_the_message(cx: &mut gpui::TestAppContext) {
            let window = opened(cx, &[("one", "Hello"), ("two", "Hello again")]);
            window
                .update(cx, |notch, _, cx| {
                    notch.drawn = true;
                    notch.since = Instant::now() - OPENING;
                    cx.notify();
                })
                .expect("the panel is open");
            let mut cx = gpui::VisualTestContext::from_window(window.into(), cx);
            cx.run_until_parked();
            let first_button = point(px(ROOM + EDGE + 40.), px(32. + LINES + 20.));
            cx.simulate_click(first_button, gpui::Modifiers::none());
            window
                .update(&mut cx, |notch, _, _| {
                    assert_eq!(notch.phase, Phase::Opening);
                    assert_eq!(notch.queue.len(), 1);
                })
                .expect("the panel is open");
            let words = point(px(ROOM + EDGE + 90.), px(32. + 20.));
            cx.simulate_click(words, gpui::Modifiers::none());
            window
                .update(&mut cx, |notch, _, _| {
                    assert_eq!(notch.phase, Phase::Closing)
                })
                .expect("the panel is open");
        }

        #[gpui::test]
        fn opening_a_message_puts_the_panel_away_whatever_waits(cx: &mut gpui::TestAppContext) {
            let window = opened(cx, &[("one", "Hello"), ("two", "Hello again")]);
            window
                .update(cx, |notch, _, cx| {
                    notch.answer(NoteAction::Open, cx);
                    assert_eq!(notch.phase, Phase::Closing);
                })
                .expect("the panel is open");
        }

        #[gpui::test]
        fn a_code_in_the_first_words_is_copied(cx: &mut gpui::TestAppContext) {
            let window = opened(cx, &[("one", "Your sign-in code is 482913.")]);
            window
                .update(cx, |notch, _, cx| {
                    let code = notch.queue[0].code.clone().expect("a code");
                    notch.copy(&code, cx);
                    assert!(notch.copied);
                })
                .expect("the panel is open");
            let copied = cx.read_from_clipboard().and_then(|item| item.text());
            assert_eq!(copied.as_deref(), Some("482913"));
        }

        #[test]
        fn a_screen_without_a_notch_has_none() {
            let screen = NSRect::new(0., 0., 2560., 1440.);
            assert_eq!(between(screen, NSRect::default(), NSRect::default()), None);
        }

        #[test]
        fn the_panel_opens_from_the_notch_and_settles() {
            assert_eq!(spring(0.), 0.);
            assert_eq!(spring(1.), 1.);
            let past = (0..100).map(|i| spring(i as f32 / 100.)).fold(0., f32::max);
            let each_side = WIDTH / 2. * (past - 1.) + EAR;
            assert!(past > 1. && each_side < ROOM, "goes past to {past}");
            assert!((spring(0.99) - 1.).abs() < 0.01);
        }

        #[test]
        fn the_words_fit_as_soon_as_they_show() {
            let (notch_w, whole) = (185., LINES + BUTTONS + FOOT);
            assert!(notch_w + (WIDTH - notch_w) * ROOM_FOR_WORDS >= WIDTH - 2. * EDGE);
            assert!(whole * ROOM_FOR_WORDS >= LINES + BUTTONS);
        }
    }
}
