//! Moving a meeting out of the way of another: the free times to choose from, and the email
//! that asks its organizer for one of them. Nothing goes out before Send, and Undo takes it
//! back as it does a message.

use nimbra_core::calendar::{Answer, Draft};

use super::book::Stretch;
use super::card::said_times;
use super::changes::Change;
use super::grid::{Where, accent, title_of, whens};
use super::solve::{Gets, Shown};
use super::sync::Done;
use super::*;
use crate::ai::{
    self, Update,
    actions::Action as Help,
    model::AiError,
    prompt::{Job as Request, tidy},
    settings as ai_settings,
};
use crate::theme::mixed;
use crate::when;

/// A request whose message is being written another way in the composer. It is a message like
/// any other then, and nothing goes with it: the user answers the invitation themselves.
pub struct Rewriting {
    composer: u64,
    to: String,
    moving: EventKey,
    at: Stretch,
}

/// The serials of the emails the calendar sends, clear of the composers' and the
/// assistants'.
const MAIL_SERIALS: u64 = 1 << 50;

impl Nimbra {
    /// Whether another time can be asked for, or given, for this meeting: a timed one still
    /// to come, that is the user's or has someone to ask.
    pub(super) fn can_move(&self, event: &Event) -> bool {
        !event.start.is_day()
            && event.start.moment() > self.calendar.now()
            && self.calendar.asked_of(event).is_none()
            && (self.is_editable(event) || self.can_ask(event))
    }

    /// Whether its organizer can be written to: there is one, and an account to write from.
    fn can_ask(&self, event: &Event) -> bool {
        !event.mine
            && event.organizer.is_some()
            && (self.is_demo() || self.asks_from(event).is_some())
    }

    /// Starts moving `moving`, out of the way of `keep` when there is one, which gets what is
    /// beside it.
    pub(super) fn solve(
        &mut self,
        keep: Option<solve::Kept>,
        moving: EventKey,
        cx: &mut Context<Self>,
    ) {
        let now = self.calendar.now();
        let on_top = keep
            .as_ref()
            .is_some_and(|(_, gets)| matches!(gets, Gets::Time(_)));
        let in_panel = on_top || self.calendar.card.is_some();
        let book = &self.calendar.book;
        let Some(event) = book.find(&moving) else {
            return;
        };
        let keep = keep
            .as_ref()
            .and_then(|(key, gets)| Some((book.find(key)?, *gets)));
        let known = self.knows_calendar_on(event.start.moment().date_naive());
        let closed = |day| !self.knows_calendar_on(day);
        let solving = Solving::new(book, keep, event, now, closed);
        // The meeting put on top of it stays there, to be moved alone.
        if solving.is_some() || !on_top {
            self.calendar.close_over();
        }
        if solving.is_none() {
            self.notice = Some(if known {
                t!("calendar-no-free-time")
            } else {
                t!("calendar-not-all-read")
            });
            cx.notify();
            return;
        }
        self.calendar.solving = solving;
        self.pending_focus = Some(self.focus.clone());
        // The day panel is too narrow to choose in; an invitation has the room.
        if in_panel && !self.calendar.open {
            return self.show_on_week(cx);
        }
        if self.calendar.open {
            self.show_picked_time(cx);
        } else if let Some(mut solving) = self.calendar.solving.take() {
            solving.shown = Shown::Email(self.thread_read());
            self.calendar.solving = Some(solving);
        }
        cx.notify();
    }

    /// "Show on the week": the same request, on the calendar's page.
    pub(super) fn show_on_week(&mut self, cx: &mut Context<Self>) {
        let solving = self.calendar.solving.take();
        self.open_calendar(cx);
        self.calendar.solving = solving.map(|solving| Solving {
            shown: Shown::Page,
            ..solving
        });
        if self.calendar.prefs.span != Span::Week {
            self.set_calendar_span(Span::Week, cx);
        }
        self.show_picked_time(cx);
    }

    /// The page on the day of the time picked.
    fn show_picked_time(&mut self, cx: &mut Context<Self>) {
        let Some((start, end)) = self.calendar.solving.as_ref().map(Solving::picked) else {
            return;
        };
        if self.calendar.prefs.span == Span::Month {
            self.set_calendar_span(Span::Week, cx);
        }
        let day = start.date_naive();
        if !self.calendar.days().contains(&day) {
            self.show_day(day, cx);
        }
        self.reveal_on_page(start, end);
    }

    /// 1, 2 and 3, or a click on a time.
    pub(super) fn pick_time(&mut self, pick: usize, cx: &mut Context<Self>) {
        let Some(solving) = &mut self.calendar.solving else {
            return;
        };
        solving.choose(pick);
        self.calendar.writing = None;
        if self.calendar.open {
            self.show_picked_time(cx);
        }
        cx.notify();
    }

    /// An event was let go at another time: it moves there, or its organizer is asked to
    /// move it.
    pub(super) fn move_event(&mut self, event: Event, to: Stretch, cx: &mut Context<Self>) {
        if self
            .calendar
            .solving
            .as_ref()
            .is_some_and(|solving| solving.moving.is(&event))
        {
            if let Some(solving) = &mut self.calendar.solving {
                solving.place(to);
            }
            self.calendar.writing = None;
            cx.notify();
            return;
        }
        let mine = self.is_editable(&event);
        // Of whole days, that is said in its form, which has them.
        if mine && event.start.is_day() && !event.guests.is_empty() {
            return self.edit_event_at(event, to, cx);
        }
        let shown = if self.calendar.open {
            Shown::Page
        } else {
            Shown::Panel
        };
        let placed = Solving::placed(&event, to, shown);
        // Its guests hear of it, its organizer is asked, or the meeting it falls on can move
        // too: that is said, and sent, by hand.
        if !mine || !event.guests.is_empty() || self.way_out_of_placed(&placed).is_some() {
            self.calendar.close_over();
            self.calendar.solving = Some(placed);
            // A month has no hours to say it beside.
            if self.calendar.open && self.calendar.prefs.span == Span::Month {
                self.show_picked_time(cx);
            }
            cx.notify();
            return;
        }
        self.calendar.close_over();
        let title = title_of(&event);
        let done = Done {
            label: t!("calendar-moved", title = title.as_ref()),
            changes: vec![moved(&event, to)],
            ..Done::default()
        };
        self.change_calendar(done, cx);
    }

    /// The way out for a meeting of the user's own put on top of another: that one moves, or
    /// its organizer is asked to move it, and the first goes where it was put.
    pub(super) fn way_out_of_placed(
        &self,
        solving: &Solving,
    ) -> Option<(Option<solve::Kept>, EventKey, SharedString)> {
        let book = &self.calendar.book;
        let placed = book.find(&solving.moving)?;
        if !solving.placed
            || solving.keep.is_some()
            || placed.start.is_day()
            || !self.is_editable(placed)
        {
            return None;
        }
        let met = solving.in_the_way(book)?;
        if !self.calendar_shows(met) || !self.can_move(met) {
            return None;
        }
        let title = title_of(met);
        let label = match met.organizer.as_ref().filter(|_| !self.is_editable(met)) {
            Some(organizer) => t!(
                "calendar-ask-title",
                name = solve::first_name(organizer),
                title = title.as_ref()
            ),
            None => t!("calendar-move-title", title = title.as_ref()),
        };
        let keep = (EventKey::of(placed), Gets::Time(solving.picked()));
        Some((Some(keep), EventKey::of(met), label))
    }

    /// The user's first name, to sign with, as the account it goes from has it.
    fn signs_as(&self, event: &Event) -> String {
        if self.is_demo() {
            return sample::ME.into();
        }
        let name = match self.asks_from(event) {
            Some((_, Some(from))) if !from.name.is_empty() => from.name,
            Some((account, _)) => account.name.clone(),
            None => String::new(),
        };
        name.split_whitespace().next().unwrap_or_default().into()
    }

    /// The mail account a request goes from, and its alias when it is not from its own
    /// address: the address the organizer invited, the calendar's, whichever account has it.
    /// Else an account of the calendar's Space: what is work never goes from home.
    fn asks_from(
        &self,
        event: &Event,
    ) -> Option<(&crate::settings::AccountRef, Option<mail::Person>)> {
        let accounts = &self.calendar.prefs.accounts;
        let calendar = accounts
            .iter()
            .find(|account| account.id == event.account)?;
        let mut on = self.settings.on_accounts();
        if let Some(account) = on.find(|account| account.owns(&calendar.email)) {
            return Some((account, self.alias_from(&account.id, &calendar.email)));
        }
        let space = self.calendar_spaces().remove(&event.account);
        let of_its_space: Vec<_> = self
            .settings
            .on_accounts()
            .filter(|account| {
                space
                    .as_ref()
                    .is_none_or(|space| self.settings.space_of(&account.id) == space)
            })
            .collect();
        let account = of_its_space
            .iter()
            .find(|account| account.id == self.account_id)
            .or(of_its_space.first())?;
        Some((account, account.default_from()))
    }

    /// The address the request goes from, as its box says.
    fn asks_as(&self, event: &Event) -> Option<String> {
        if self.is_demo() {
            let accounts = &self.calendar.prefs.accounts;
            let account = accounts.iter().find(|a| a.id == event.account)?;
            return Some(account.email.clone());
        }
        let (account, from) = self.asks_from(event)?;
        Some(from.map_or_else(|| account.email.clone(), |from| from.address))
    }

    /// The signature the request goes with, under its words, as text.
    fn asking_signature(&self, event: &Event) -> Option<String> {
        let (account, from) = self.asks_from(event)?;
        let (_, html) = self.default_signature_for(&account.id, from.as_ref())?;
        let text = nimbra_core::signature::to_text(&html);
        (!text.trim().is_empty()).then_some(text)
    }

    /// The email as it is now: the user's words, or those made here.
    fn asking_words(&self, solving: &Solving, moving: &Event) -> String {
        solving
            .words
            .clone()
            .unwrap_or_else(|| solve::words(moving, solving.picked(), &self.signs_as(moving)))
    }

    /// ⌘↩ and the button: the meeting moves, or its organizer is asked to move it, and the
    /// one it made room for gets its yes, or the time it was put at.
    pub(super) fn send_ask(&mut self, cx: &mut Context<Self>) {
        if !self.is_ask_on_screen() {
            return;
        }
        let Some(solving) = self.calendar.solving.clone() else {
            return;
        };
        let book = &self.calendar.book;
        let Some(moving) = book.find(&solving.moving).cloned() else {
            return;
        };
        // The help is still writing, or the time is no better than the one it has.
        if solving.is_stuck(book) || self.calendar.writing.is_some() {
            return;
        }
        let kept = solving.keep.as_ref();
        let kept = kept.and_then(|(key, gets)| Some((book.find(key)?, *gets)));
        let with_it = kept.and_then(|(kept, gets)| match gets {
            Gets::Yes(times) => {
                let waits = self.is_answerable(kept) && kept.answer == Some(Answer::Waiting);
                waits.then(|| Change::Answer {
                    event: Box::new(kept.clone()),
                    answer: Answer::Yes,
                    times,
                })
            }
            Gets::Time(at) => self.is_editable(kept).then(|| moved(kept, at)),
        });
        let to = solving.picked();
        let title = title_of(&moving);
        if self.is_editable(&moving) {
            self.calendar.close_over();
            let done = Done {
                label: t!("calendar-moved", title = title.as_ref()),
                changes: std::iter::once(moved(&moving, to)).chain(with_it).collect(),
                ..Done::default()
            };
            self.change_calendar(done, cx);
            return;
        }
        let words = self.asking_words(&solving, &moving);
        let mail = match self.asking_mail(&moving, &words) {
            Ok(mail) => mail,
            Err(why) => {
                self.notice = Some(why);
                cx.notify();
                return;
            }
        };
        if let Some(job) = &mail {
            self.sends.push(job.clone());
            let keeping = job.clone();
            cx.background_executor()
                .spawn(async move { keeping.keep_asking() })
                .detach();
        }
        let name = moving.organizer.as_ref().map(solve::first_name);
        self.calendar.close_over();
        let done = Done {
            label: t!("calendar-asked", name = name.unwrap_or_default()),
            changes: with_it.into_iter().collect(),
            asked: Some(asked(&moving, to)),
            mail,
        };
        self.change_calendar(done, cx);
    }

    /// The email to the organizer, ready for the outbox. `None` with the sample: nothing is
    /// sent.
    fn asking_mail(
        &mut self,
        moving: &Event,
        words: &str,
    ) -> Result<Option<Arc<Job>>, SharedString> {
        if self.is_demo() {
            return Ok(None);
        }
        let failed = || t!("calendar-ask-failed");
        let organizer = moving.organizer.as_ref().ok_or_else(failed)?;
        let (account, from) = self.asks_from(moving).ok_or_else(failed)?;
        let account_id = account.id.clone();
        let title = title_of(moving);
        let subject = t!("calendar-ask-subject", title = title.as_ref());
        let mut outgoing = crate::mcp::drafts::new_message(
            &self.settings,
            account,
            from,
            (&organizer.email, &subject, words),
        );
        outgoing.protection = self.new_protection(&account_id);
        crate::outbox::ready(&outgoing).map_err(|_| failed())?;
        if let Some(problem) = self.protection_problem(&account_id, &outgoing) {
            return Err(problem);
        }
        let client = self.client_for(Some(&account_id)).ok_or_else(failed)?;
        let store = self.store_of(&account_id);
        let mail = QueuedMail {
            draft_id: None,
            outgoing,
        };
        let serial = MAIL_SERIALS + self.calendar.sync.next_serial();
        Job::new(account_id, serial, client, store, mail)
            .map(Some)
            .map_err(|_| failed())
    }

    /// Opens the message in the composer, to write it another way.
    pub(super) fn edit_ask(&mut self, cx: &mut Context<Self>) {
        if self.compose.is_some() {
            self.notice = Some(t!("system-mailto-busy"));
            cx.notify();
            return;
        }
        let Some(solving) = self.calendar.solving.clone() else {
            return;
        };
        let Some(moving) = self.calendar.book.find(&solving.moving).cloned() else {
            return;
        };
        let Some(organizer) = &moving.organizer else {
            return;
        };
        let title = title_of(&moving);
        let words = self.asking_words(&solving, &moving);
        let percent = crate::app::diagnostics::percent;
        let link = format!(
            "mailto:{}?subject={}&body={}",
            percent(&organizer.email),
            percent(&t!("calendar-ask-subject", title = title.as_ref())),
            percent(&words)
        );
        let asker = self
            .asks_from(&moving)
            .map(|(account, from)| (account.id.clone(), from));
        let to = organizer.email.clone();
        self.calendar.close_over();
        self.close_calendar(cx);
        self.open_mailto(&link, asker.as_ref().map(|(id, _)| id.clone()), None, cx);
        if let Some((account, from)) = asker {
            let protection = self.new_protection(&account);
            let signature = self.default_signature_for(&account, from.as_ref());
            if let Some(composer) = &mut self.compose {
                composer.from = from;
                composer.protection = protection;
                composer.show_signature = signature.is_some();
                composer.signature = signature;
            }
        }
        self.calendar.rewriting = self.compose.as_ref().map(|composer| Rewriting {
            composer: composer.serial,
            to,
            moving: solving.moving.clone(),
            at: solving.picked(),
        });
        let kept = solving.kept(&self.calendar.book);
        if let Some(kept) = kept.filter(|_| solving.kept_at().is_some()) {
            let title = title_of(kept);
            self.notice = Some(t!("calendar-not-moved", title = title.as_ref()));
        } else if let Some(organizer) = kept
            .filter(|kept| kept.answer == Some(Answer::Waiting))
            .and_then(|kept| kept.organizer.as_ref())
        {
            let name = solve::first_name(organizer);
            self.notice = Some(t!("calendar-yes-by-hand", name = name));
        }
        cx.notify();
    }

    /// A message from the composer has gone. When it was a request written another way, its
    /// organizer is known as asked, unless it went to someone else in the end or its words no
    /// longer say the time.
    pub(in crate::app) fn rewritten_ask_went(&mut self, sent: &Composer, cx: &App) {
        let rewriting = &mut self.calendar.rewriting;
        let Some(rewriting) = rewriting.take_if(|asked| asked.composer == sent.serial) else {
            return;
        };
        let is_to = |to: &String| mail::address_of(to).eq_ignore_ascii_case(&rewriting.to);
        let says_when = sent
            .typed(cx)
            .contains(&when::local(rewriting.at.0, when::TIME));
        let moving = self.calendar.book.find(&rewriting.moving);
        if let Some(moving) = moving.filter(|_| says_when && sent.chips[0].iter().any(is_to)) {
            let asked = asked(moving, rewriting.at);
            self.calendar.asked.push(asked);
            self.save_asked();
        }
    }

    /// Has writing help say it better. Its answer takes the message's place.
    fn help_ask(&mut self, cx: &mut Context<Self>) {
        let settings = ai_settings::load();
        let Some(solving) = self.calendar.solving.clone() else {
            return;
        };
        let Some(moving) = self.calendar.book.find(&solving.moving).cloned() else {
            return;
        };
        let job = Request {
            subject: moving.title.clone(),
            text: self.asking_words(&solving, &moving),
            me: self.signs_as(&moving),
            budget: settings.budget(),
            ..Default::default()
        };
        let mut running = ai::start(Help::Improve, job, settings);
        let stop = ai::StopOnDrop(running.cancel.clone());
        self.calendar.writing = Some(cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            let _stop = stop;
            let mut text = String::new();
            let mut failed = None;
            while let Some(update) = running.updates.next().await {
                match update {
                    Update::Voice(_) => {}
                    Update::Text(more) => text.push_str(&more),
                    Update::Done => break,
                    Update::Cut => {
                        failed = Some(t!("calendar-help-cut"));
                        break;
                    }
                    Update::Failed(error) => {
                        failed = (!matches!(error, AiError::Cancelled))
                            .then(|| crate::i18n::lookup(error.message_key(), None));
                        break;
                    }
                }
            }
            this.update(cx, |this, cx| {
                this.calendar.writing = None;
                let text = tidy(&text);
                match (failed, &mut this.calendar.solving) {
                    (Some(why), _) => this.notice = Some(why),
                    (None, Some(solving)) if !text.is_empty() => solving.words = Some(text),
                    _ => {}
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// The request, in the invitation or beside the time picked on the calendar.
    pub(super) fn ask_box(
        &self,
        t: &Theme,
        solving: &Solving,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let book = &self.calendar.book;
        let moving = book.find(&solving.moving)?;
        let mine = self.is_editable(moving);
        let title = title_of(moving);
        let name = moving
            .organizer
            .as_ref()
            .map(solve::first_name)
            .unwrap_or_default();
        let heading = if mine {
            t!("calendar-move-title", title = title.as_ref())
        } else {
            t!(
                "calendar-ask-title",
                name = name.clone(),
                title = title.as_ref()
            )
        };
        let on_page = self.calendar.open;
        let stuck = solving.is_stuck(book);
        let met = solving.in_the_way(book);
        let (over_times, warns) = match met {
            Some(met) => {
                let title = title_of(met);
                let words = if stuck && self.calendar_shows(met) {
                    t!("calendar-still-overlaps", title = title.as_ref())
                } else {
                    self.met_said(met)
                };
                (words, true)
            }
            None if !self.knows_calendar_between(solving.picked()) => {
                (t!("calendar-not-all-read"), true)
            }
            None if solving.placed => (t!("calendar-free-then"), false),
            None => (t!("calendar-next-free-times"), false),
        };
        let kept = solving.kept(book);
        let yes =
            kept.filter(|kept| solving.kept_at().is_none() && kept.answer == Some(Answer::Waiting));
        let told = solve::told_by_moving([
            mine.then_some(moving),
            kept.filter(|_| solving.kept_at().is_some()),
        ]);
        let promise = if stuck {
            t!("calendar-pick-room-for-both").to_string()
        } else {
            self.promised(solving, moving, told, yes)
        };
        let action = match (mine, told == 0, yes.is_some()) {
            (false, ..) => t!("calendar-send"),
            (true, false, _) => t!("calendar-send-update"),
            (true, true, true) => t!("calendar-yes-and-move"),
            (true, true, false) => t!("calendar-move"),
        };
        let way_out = self
            .way_out_of_placed(solving)
            .map(|way| self.way_out_button(t, way, on_page, cx));
        let blocked = stuck || self.calendar.writing.is_some();
        let send = button(t, ButtonKind::Primary, &action, Some("⌘↵"))
            .id("calendar-send")
            .reader_stop(self.key_stop("calendar-send", cx), 9., t.violet)
            .a11y_button(format!("{action}. {promise}"))
            .map(|d| {
                if blocked {
                    d.opacity(0.45).cursor_default()
                } else {
                    crate::ui::glow(d, "calendar-send", true)
                        .press_soft()
                        .on_click(cx.listener(|this, _, _, cx| {
                            cx.stop_propagation();
                            this.send_ask(cx)
                        }))
                }
            });
        let ink = if warns { t.amber } else { t.text2 };
        let ink = crate::theme::readable_text_on(ink, t.raised, t.dark);
        Some(
            div()
                .id("calendar-ask")
                .role(gpui::Role::Group)
                .aria_label(heading.clone())
                .flex()
                .flex_col()
                .gap(dp(12.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .flex_1()
                                .min_w(dp(0.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(heading),
                        )
                        .child(
                            icon_button(t, "x")
                                .id("calendar-ask-close")
                                .reader_stop(self.key_stop("calendar-ask-close", cx), 7., t.violet)
                                .my(dp(-6.))
                                .mr(dp(-6.))
                                .role(gpui::Role::Button)
                                .labelled_tip(t.dark, t!("calendar-close"), "Esc")
                                .press(t)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    cx.stop_propagation();
                                    this.calendar.close_over();
                                    cx.notify();
                                })),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(dp(6.))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .justify_between()
                                .gap_x(dp(8.))
                                .child(meta(over_times, ink).max_w_full())
                                .when(!on_page, |d| {
                                    let label = t!("calendar-show-on-week");
                                    d.child(
                                        meta(label.clone(), t.accent_text)
                                            .id("calendar-show-week")
                                            .reader_stop(
                                                self.key_stop("calendar-show-week", cx),
                                                4.,
                                                t.violet,
                                            )
                                            .a11y_button(label)
                                            .flex_none()
                                            .cursor_pointer()
                                            .hover(|s| s.underline())
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                cx.stop_propagation();
                                                this.show_on_week(cx)
                                            })),
                                    )
                                }),
                        )
                        .child(self.time_chips(t, solving, cx)),
                )
                .children(way_out.map(|button| div().flex().child(button)))
                .when(!mine, |d| {
                    d.child(self.asking_message(t, solving, moving, cx))
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(dp(12.))
                        .child(meta(promise, t.text2).flex_1().min_w(dp(0.)))
                        .child(send),
                ),
        )
    }

    /// What sending does, in words: who is asked or told of what, and who gets a `yes`.
    fn promised(
        &self,
        solving: &Solving,
        moving: &Event,
        told: usize,
        yes: Option<&Event>,
    ) -> String {
        let at = |(start, _): Stretch| when::local(start, when::WEEKDAY_DAY_TIME);
        let mine = self.is_editable(moving);
        let mut said = Vec::new();
        if !mine {
            let name = moving.organizer.as_ref().map(solve::first_name);
            let (name, time) = (name.unwrap_or_default(), at(solving.picked()));
            said.push(t!("calendar-will-be-asked", name = name, time = time));
        }
        if let Some((kept, to)) = solving.kept(&self.calendar.book).zip(solving.kept_at()) {
            let title = title_of(kept);
            said.push(t!(
                "calendar-goes-to",
                title = title.as_ref(),
                time = at(to)
            ));
        }
        if told > 0 {
            said.push(t!("calendar-guests-told", n = told));
        } else if mine {
            said.push(t!("calendar-nobody-told"));
        }
        if let Some(organizer) = yes.and_then(|kept| kept.organizer.as_ref()) {
            let name = solve::first_name(organizer);
            said.push(t!("calendar-gets-your-yes", name = name));
        }
        if let (Some(kept), Some((_, Gets::Yes(times)))) = (yes, &solving.keep)
            && let Some(which) = said_times(kept, *times)
        {
            said.push(format!("{which}.").into());
        }
        said.join(" ")
    }

    /// The times to choose from, as buttons.
    fn time_chips(&self, t: &Theme, solving: &Solving, cx: &mut Context<Self>) -> Div {
        let choices = solving.times.iter().enumerate();
        div()
            .flex()
            .flex_wrap()
            .gap(dp(6.))
            .children(choices.map(|(i, (start, _))| {
                let on = i == solving.pick;
                let label = grid::day_and_time(*start);
                let (hover, edge) = (t.hover, if on { accent() } else { t.border_strong });
                div()
                    .id(("calendar-time", i))
                    .reader_stop(self.key_stop(("calendar-time", i), cx), 9., t.violet)
                    .role(gpui::Role::RadioButton)
                    .aria_label(label.clone())
                    .aria_toggled(if on {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    })
                    .h(dp(30.))
                    .px(dp(11.))
                    .flex()
                    .items_center()
                    .rounded(dp(9.))
                    .bg(t.surface)
                    .border_1()
                    .border_color(edge)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(if on { t.accent_text } else { t.text })
                    .when(on, |d| d.bg(mixed(t.surface, t.violet, 0.08)))
                    .when(!on, |d| d.hover(move |s| s.bg(hover)))
                    .cursor_pointer()
                    .press_soft()
                    .child(label)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.pick_time(i, cx)
                    }))
            }))
    }

    /// The email as it will go: to whom, and what it says.
    fn asking_message(
        &self,
        t: &Theme,
        solving: &Solving,
        moving: &Event,
        cx: &mut Context<Self>,
    ) -> Div {
        let organizer = moving.organizer.as_ref();
        let to = organizer.map(|who| who.email.clone()).unwrap_or_default();
        let from = self.asks_as(moving);
        let settings = ai_settings::load();
        let helps = settings.ready() && !settings.needs_notice_for(&Help::Improve);
        let writing = self.calendar.writing.is_some();
        let words = self.asking_words(solving, moving);
        let signature = self.asking_signature(moving);
        let time = when::local(solving.picked().0, when::TIME);
        let silent = !words.contains(&time);
        let help_stop = self.key_stop("calendar-help", cx);
        let edit_stop = self.key_stop("calendar-ask-edit", cx);
        let link = |id: &'static str, stop, glyph: &'static str, label: SharedString| {
            let hover = t.hover;
            div()
                .id(id)
                .reader_stop(stop, 6., t.violet)
                .a11y_button(label.clone())
                .flex()
                .flex_none()
                .items_center()
                .gap(dp(5.))
                .h(dp(24.))
                .px(dp(7.))
                .rounded(dp(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .press(t)
                .child(icon(glyph, 13., t.text2))
                .child(meta(label, t.text2))
        };
        div()
            .flex()
            .flex_col()
            .gap(dp(6.))
            .child(
                div()
                    .rounded(dp(9.))
                    .bg(t.surface)
                    .border_1()
                    .border_color(t.border_strong)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(4.))
                            .pl(dp(12.))
                            .pr(dp(6.))
                            .min_h(dp(36.))
                            .py(dp(6.))
                            .border_b_1()
                            .border_color(t.border)
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(dp(0.))
                                    .text_color(t.text2)
                                    .child(
                                        div().truncate().child(t!("calendar-ask-to", address = to)),
                                    )
                                    .children(from.map(|address| {
                                        meta(t!("calendar-ask-from", address = address), t.text2)
                                            .truncate()
                                    })),
                            )
                            .when(helps && !writing, |d| {
                                d.child(
                                    link(
                                        "calendar-help",
                                        help_stop,
                                        "sparkles",
                                        t!("calendar-improve"),
                                    )
                                    .on_click(cx.listener(
                                        |this, _, _, cx| {
                                            cx.stop_propagation();
                                            this.help_ask(cx)
                                        },
                                    )),
                                )
                            })
                            .when(writing, |d| {
                                d.child(
                                    crate::ui::ai_working(
                                        t,
                                        meta(t!("calendar-improving"), t.text2),
                                    )
                                    .px(dp(7.)),
                                )
                            })
                            .child(
                                link(
                                    "calendar-ask-edit",
                                    edit_stop,
                                    "pencil",
                                    t!("calendar-edit"),
                                )
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.edit_ask(cx)
                                    },
                                )),
                            ),
                    )
                    .child(
                        div()
                            .id("calendar-ask-words")
                            .px(dp(12.))
                            .py(dp(10.))
                            .line_height(dp(20.))
                            .when(writing, |d| d.opacity(0.5))
                            .child(words)
                            .children(signature.map(|signature| {
                                div().pt(dp(10.)).text_color(t.text2).child(signature)
                            })),
                    ),
            )
            .when(silent, |d| {
                let amber = crate::theme::readable_text_on(t.amber, t.raised, t.dark);
                d.child(meta(t!("calendar-ask-silent", time = time), amber))
            })
    }

    /// The request's place on the page: beside the time picked for it.
    pub(super) fn ask_at(
        &self,
        t: &Theme,
        pick: usize,
        (place, column): (Where, usize),
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let solving = self.calendar.solving.as_ref()?;
        (place == Where::Page && solving.pick == pick)
            .then(|| self.ask_popover(t, column, cx))
            .flatten()
    }
}

/// What its organizer was asked: `moving` at another time.
fn asked(moving: &Event, to: Stretch) -> Asked {
    Asked {
        account: moving.account.clone(),
        uid: moving.uid.clone(),
        was: moving.start.moment().to_utc(),
        to: to.0.to_utc(),
    }
}

/// The event at another time, everything else about it kept.
fn moved(event: &Event, to: Stretch) -> Change {
    let (start, end) = whens(event, to);
    Change::Update {
        draft: Draft {
            start,
            end,
            ..Draft::of(event)
        },
        event: Box::new(event.clone()),
    }
}

#[cfg(test)]
pub(super) mod tests {
    use nimbra_core::calendar::Times;
    use nimbra_core::testing::Fake;

    use super::super::super::app_tests::{account, signed_in, undo_time, wait};
    use super::super::tests::Cx;
    use super::*;

    pub fn find(n: &Nimbra, id: &str) -> Event {
        let mut events = n.calendar.book.events.iter();
        events.find(|event| event.id == id).unwrap().clone()
    }

    /// A mailbox signed in, whose calendars are the sample's, with the request to move
    /// Pricing review out of the way of Design crit open on the page.
    pub fn asking(nimbra: &Entity<Nimbra>, cx: &mut Cx, calendar_email: &str) {
        nimbra.update(cx, |n, cx| {
            let mut accounts = sample::accounts();
            for account in &mut accounts {
                account.email = calendar_email.into();
            }
            n.connect_sample_calendars(accounts, cx);
        });
        cx.run_until_parked();
        nimbra.update(cx, |n, cx| {
            n.open_calendar(cx);
            let keys = ["crit", "pricing-review"].map(|id| EventKey::of(&find(n, id)));
            let [keep, moving] = keys;
            n.solve(Some((keep, Gets::Yes(Times::This))), moving, cx);
            assert!(n.calendar.solving.is_some());
        });
        cx.run_until_parked();
    }

    /// The answer to Design crit that this provider has.
    pub fn answer_at(provider: &Arc<dyn Provider>) -> Option<Answer> {
        let around = |days| Utc::now() + chrono::Duration::days(days);
        let events = provider.events("studio", around(-4000), around(4000));
        let events = events.unwrap();
        events.iter().find(|event| event.id == "crit")?.answer
    }

    fn told(nimbra: &Entity<Nimbra>, cx: &mut Cx) -> Option<Answer> {
        nimbra.read_with(cx, |n, _| {
            answer_at(n.calendar.sync.provider(sample::HELLO).unwrap())
        })
    }

    #[test]
    fn the_yes_is_given_once_the_request_has_gone_and_not_before() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        asking(&nimbra, cx, "me@example.com");
        cx.simulate_keystrokes("cmd-enter");
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            assert_eq!(find(n, "crit").answer, Some(Answer::Yes), "at once here");
        });
        assert!(fake.sent.lock().unwrap().is_empty());
        assert_eq!(told(&nimbra, cx), Some(Answer::Waiting));
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        wait(cx, Duration::from_secs(5));
        {
            let sent = fake.sent.lock().unwrap();
            let [mail] = sent.as_slice() else {
                panic!("{} messages", sent.len());
            };
            assert!(mail.to.contains("jonah@northwind.studio"), "{}", mail.to);
            assert!(mail.subject.contains("Pricing review"));
        }
        assert_eq!(told(&nimbra, cx), Some(Answer::Yes));
        nimbra.read_with(cx, |n, _| {
            assert!(n.calendar.asked_of(&find(n, "pricing-review")).is_some());
        });
    }

    #[test]
    fn a_request_that_may_not_have_gone_gives_no_yes_and_says_so() {
        let fake = Fake::new("me@example.com");
        fake.send_answer_lost
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        asking(&nimbra, cx, "me@example.com");
        cx.simulate_keystrokes("cmd-enter");
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        wait(cx, Duration::from_secs(5));
        assert_eq!(told(&nimbra, cx), Some(Answer::Waiting));
        nimbra.read_with(cx, |n, _| {
            assert_eq!(find(n, "crit").answer, Some(Answer::Waiting));
            assert!(n.calendar.asked_of(&find(n, "pricing-review")).is_none());
            let said = n.notice.clone().unwrap_or_default();
            assert!(
                said.contains(t!("calendar-yes-not-given").as_ref()),
                "{said}"
            );
        });
    }

    #[test]
    fn a_request_that_waits_for_the_connection_gives_no_yes_and_says_so() {
        let fake = Fake::new("me@example.com");
        let offline = &fake.sending_unreachable;
        offline.store(true, std::sync::atomic::Ordering::SeqCst);
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        asking(&nimbra, cx, "me@example.com");
        cx.simulate_keystrokes("cmd-enter");
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        wait(cx, Duration::from_secs(5));
        assert!(fake.sent.lock().unwrap().is_empty());
        assert_eq!(told(&nimbra, cx), Some(Answer::Waiting));
        nimbra.read_with(cx, |n, _| {
            assert_eq!(n.queue.len(), 1, "it goes by itself later");
            assert_eq!(find(n, "crit").answer, Some(Answer::Waiting));
            assert!(n.calendar.asked_of(&find(n, "pricing-review")).is_some());
            let said = n.notice.clone().unwrap_or_default();
            assert!(said.contains(t!("calendar-yes-waits").as_ref()), "{said}");
        });
    }

    #[test]
    fn a_request_written_another_way_is_a_message_and_gives_no_yes() {
        for later in [false, true] {
            let fake = Fake::new("me@example.com");
            let mut app = gpui::TestAppContext::single();
            let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
            asking(&nimbra, cx, "me@example.com");
            nimbra.update(cx, |n, cx| n.edit_ask(cx));
            cx.run_until_parked();
            nimbra.update(cx, |n, cx| {
                let said = n.notice.clone().unwrap_or_default();
                assert_eq!(said, t!("calendar-yes-by-hand", name = "Elena"));
                let tomorrow = Utc::now() + chrono::Duration::days(1);
                match later {
                    true => n.schedule_send(tomorrow.timestamp_millis(), cx),
                    false => n.send_mail(cx),
                }
            });
            cx.run_until_parked();
            let undo = undo_time(&nimbra, cx);
            wait(cx, undo);
            wait(cx, Duration::from_secs(5));
            assert_eq!(fake.sent.lock().unwrap().len(), usize::from(!later));
            assert_eq!(told(&nimbra, cx), Some(Answer::Waiting));
            nimbra.read_with(cx, |n, _| {
                assert_eq!(find(n, "crit").answer, Some(Answer::Waiting));
                let pricing = find(n, "pricing-review");
                assert_eq!(n.calendar.asked_of(&pricing).is_some(), !later);
            });
        }
    }

    #[test]
    fn a_move_refused_gives_no_yes_and_says_so() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        asking(&nimbra, cx, "me@example.com");
        nimbra.update(cx, |n, cx| {
            // The user's own meeting, deleted at its provider since it was read.
            n.with_sample_events(|event| {
                if event.id == "pricing-review" {
                    (event.mine, event.can_change) = (true, true);
                    event.organizer = None;
                }
            });
            let pricing = find(n, "pricing-review");
            let provider = n.calendar.sync.provider(sample::WORK).unwrap();
            provider.delete(&pricing, Times::This).unwrap();
            n.send_ask(cx);
        });
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        wait(cx, Duration::from_secs(5));
        assert_eq!(told(&nimbra, cx), Some(Answer::Waiting));
        nimbra.read_with(cx, |n, _| {
            let said = n.notice.clone().unwrap_or_default();
            assert!(
                said.contains(t!("calendar-yes-not-given").as_ref()),
                "{said}"
            );
        });
    }

    /// Lunch with Ana put where Pricing review is, which its organizer is asked to move.
    /// Whether its provider was told of the new time, once the request went or did not.
    fn lunch_in_its_place(fake: Arc<Fake>) -> (bool, String) {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake);
        asking(&nimbra, cx, "me@example.com");
        let to = nimbra.update(cx, |n, cx| {
            n.calendar.close_over();
            let pricing = find(n, "pricing-review");
            let start = pricing.start.moment();
            let to = (start, start + chrono::Duration::hours(1));
            n.move_event(find(n, "lunch"), to, cx);
            let placed = n.calendar.solving.clone().expect("said first");
            let (keep, moving, _) = n.way_out_of_placed(&placed).expect("a way out");
            assert!(moving.is(&pricing));
            n.solve(keep, moving, cx);
            n.send_ask(cx);
            to
        });
        let undo = undo_time(&nimbra, cx);
        wait(cx, undo);
        wait(cx, Duration::from_secs(5));
        nimbra.read_with(cx, |n, _| {
            let provider = n.calendar.sync.provider(sample::HELLO).unwrap();
            let around = |days| Utc::now() + chrono::Duration::days(days);
            let events = provider.events("studio", around(-4000), around(4000));
            let events = events.unwrap();
            let theirs = events.iter().find(|event| event.id == "lunch").unwrap();
            let moved = theirs.start.moment() == to.0;
            assert_eq!(find(n, "lunch").start.moment() == to.0, moved);
            (moved, n.notice.clone().unwrap_or_default().to_string())
        })
    }

    #[test]
    fn a_meeting_put_on_top_of_another_moves_with_the_request_or_says_it_did_not() {
        let fake = Fake::new("me@example.com");
        assert!(lunch_in_its_place(fake.clone()).0);
        let sent = fake.sent.lock().unwrap().len();
        assert_eq!(sent, 1);
        let lost = Fake::new("me@example.com");
        lost.send_answer_lost
            .store(true, std::sync::atomic::Ordering::SeqCst);
        let (moved, said) = lunch_in_its_place(lost);
        assert!(!moved);
        let unsaid = t!("calendar-not-moved", title = "Lunch with Ana");
        assert!(said.contains(unsaid.as_ref()), "{said}");
    }

    #[test]
    fn the_signature_it_goes_with_shows_under_its_words() {
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, Fake::new("me@example.com"));
        asking(&nimbra, cx, "me@example.com");
        nimbra.update(cx, |n, _| {
            let pricing = find(n, "pricing-review");
            assert_eq!(n.asking_signature(&pricing), None);
            let account = n.account_id.clone();
            n.settings.signatures.push(crate::settings::Signature {
                id: "one".into(),
                account,
                name: "One".into(),
                html: "<p>Mira, <b>Northwind</b></p>".into(),
                shared: false,
                picture: None,
            });
            let signature = n.asking_signature(&pricing);
            assert_eq!(signature.as_deref(), Some("Mira, Northwind"));
        });
    }

    #[test]
    fn a_request_goes_from_the_address_that_was_invited() {
        let fake = Fake::new("me@example.com");
        let mut app = gpui::TestAppContext::single();
        let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
        nimbra.update(cx, |n, _| {
            let mut other = account("other", "other@example.com", None);
            other.aliases = vec![crate::settings::Alias {
                address: "press@example.com".into(),
                name: "Mira, press".into(),
                ..Default::default()
            }];
            n.settings.accounts.push(other);
        });
        for (calendar, account, from) in [
            ("ME@example.com", "me@example.com", None),
            (
                "press@example.com",
                "other@example.com",
                Some("press@example.com"),
            ),
            // In no mailbox: the one on screen writes, being of the same Space.
            ("elsewhere@example.com", "me@example.com", None),
        ] {
            asking(&nimbra, cx, calendar);
            nimbra.read_with(cx, |n, _| {
                let pricing = find(n, "pricing-review");
                let (by, alias) = n.asks_from(&pricing).expect("someone to write");
                assert_eq!(by.email, account, "{calendar}");
                assert_eq!(alias.map(|alias| alias.address).as_deref(), from);
                let shown = n.asks_as(&pricing);
                assert_eq!(shown.as_deref(), Some(from.unwrap_or(account)));
            });
        }
    }
}
