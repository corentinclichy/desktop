//! A day beside the mail: a panel on the right of the window, with the next meeting to join,
//! the day's hours, and an event being written without leaving the email it is about.

use std::time::{Duration, Instant};

use gpui::Animation;

use super::super::list::READER_MIN;
use super::grid::{Hours, Look, Where, title_of};
use super::*;
use crate::when;

pub(super) const WIDTH: f32 = 352.;
/// The narrowest it gets, to leave an email readable beside it (`READER_MIN`).
const MIN_WIDTH: f32 = 280.;
/// The height of an hour in the panel.
pub const HOUR: f32 = 52.;
/// The next meeting shows from this long before it starts.
const AHEAD: chrono::Duration = chrono::Duration::minutes(30);

pub struct DayPanel {
    day: NaiveDate,
    open: bool,
    toggled: Option<Instant>,
    slides: usize,
    pub hours: Hours,
}

impl DayPanel {
    pub fn new(today: NaiveDate) -> Self {
        let hours = Hours::default();
        hours.show_from_morning();
        DayPanel {
            day: today,
            open: false,
            toggled: None,
            slides: 0,
            hours,
        }
    }

    pub fn day(&self) -> NaiveDate {
        self.day
    }
}

/// The meeting to say over the hours: one that starts soon, or that is on, to join late. Of
/// several, the one whose start is the nearest: a long one that began a while ago gives way to
/// the next, and one that has just begun does not.
fn next_of(events: Vec<Event>, now: DateTime<Local>) -> Option<Event> {
    events
        .into_iter()
        .filter(|event| !layout::is_long(event) && event.end.moment() > now)
        .filter(|event| event.start.moment() - now <= AHEAD)
        .min_by_key(|event| {
            let away = event.start.moment() - now;
            (
                away.abs(),
                away < chrono::Duration::zero(),
                event.join.is_none(),
            )
        })
}

/// How wide the panel is in a window of `window` points with a sidebar `docked` that wide.
/// `None`: there is no room for an email and a day side by side.
fn width_in(window: f32, docked: f32) -> Option<f32> {
    let left = window - docked - READER_MIN;
    (left >= MIN_WIDTH).then(|| left.min(WIDTH))
}

impl Nimbra {
    /// D, and the button over the email.
    pub(in crate::app) fn toggle_day_panel(&mut self, cx: &mut Context<Self>) {
        if self.calendar.open {
            return;
        }
        if self.is_day_panel_shown() {
            self.close_day_panel(cx);
        } else if self.calendar.is_connected() {
            // The day of the invitation being read, else today.
            let now = self.calendar.now();
            let day = self
                .mail_day()
                .filter(|day| *day >= now.date_naive())
                .unwrap_or(now.date_naive());
            self.look_at_day(day, cx);
        } else {
            self.open_calendar(cx);
        }
    }

    /// A day beside the mail, which a sidebar shown in a narrow window makes room for, or on
    /// the calendar's page in a window too narrow for both.
    pub(super) fn look_at_day(&mut self, day: NaiveDate, cx: &mut Context<Self>) {
        if self.sidebar_open && self.day_panel_width().is_none() {
            let window = self.frame.map_or(f32::MAX, |f| from_screen(f.size.width));
            if width_in(window, 0.).is_some() {
                self.narrow_sidebar(cx);
            }
        }
        if self.day_panel_width().is_some() {
            self.open_day_panel(cx);
            self.show_panel_day(day, cx);
        } else {
            self.open_calendar(cx);
            self.show_day(day, cx);
        }
    }

    pub(super) fn open_day_panel(&mut self, cx: &mut Context<Self>) {
        if !self.calendar.panel.open {
            self.slide_day_panel(true);
            self.calendar.panel.hours.show_from_morning();
        }
        self.read_calendars(cx);
        cx.notify();
    }

    pub(super) fn close_day_panel(&mut self, cx: &mut Context<Self>) {
        if self.calendar.panel.open {
            self.slide_day_panel(false);
            self.calendar.close_over();
            self.pending_focus = Some(self.focus.clone());
            cx.notify();
        }
    }

    fn slide_day_panel(&mut self, open: bool) {
        let panel = &mut self.calendar.panel;
        panel.open = open;
        panel.slides += 1;
        panel.toggled = (!crate::system::reduces_motion()).then(Instant::now);
    }

    pub(super) fn show_panel_day(&mut self, day: NaiveDate, cx: &mut Context<Self>) {
        self.calendar.panel.day = day;
        self.calendar.card = None;
        self.read_calendars(cx);
        cx.notify();
    }

    /// How wide the panel is, open or not. `None` in a window too narrow for it.
    pub(super) fn day_panel_width(&self) -> Option<f32> {
        let window = self.frame.map_or(f32::MAX, |f| from_screen(f.size.width));
        self.day_panel_width_in(window)
    }

    fn day_panel_width_in(&self, window: f32) -> Option<f32> {
        let docked = if self.sidebar_open { self.side_w() } else { 0. };
        width_in(window, docked)
    }

    pub(super) fn is_day_panel_shown(&self) -> bool {
        self.calendar.panel.open && !self.calendar.open && self.day_panel_width().is_some()
    }

    /// The width the panel takes from the list and the reading pane.
    pub(in crate::app) fn day_panel_room(&self) -> f32 {
        let width = self.day_panel_width();
        width.filter(|_| self.is_day_panel_shown()).unwrap_or(0.)
    }

    /// The width it takes in a window of `window` points beside a sidebar `docked` that wide,
    /// when it is open and fits.
    pub(in crate::app) fn day_panel_wants(&self, window: f32, docked: f32) -> f32 {
        let calendar = &self.calendar;
        if calendar.panel.open && !calendar.open && width_in(window, docked).is_some() {
            WIDTH
        } else {
            0.
        }
    }

    /// A window that got too narrow for the panel goes without it until it is wider: what was
    /// being written in it is put away, as when its calendar leaves the view.
    pub(in crate::app) fn fit_day_panel(&mut self, window: f32, cx: &mut Context<Self>) {
        let calendar = &self.calendar;
        if calendar.panel.open && !calendar.open && self.day_panel_width_in(window).is_none() {
            self.put_away_form(cx);
            self.calendar.card = None;
        }
    }

    /// The panel's place in the window's row, sliding as the list's does.
    pub(in crate::app) fn day_panel_slot(
        &self,
        pane: &Entity<super::super::panes::PaneView>,
    ) -> Option<AnyElement> {
        use super::super::sidebar;
        let slide = Duration::from_secs_f32(sidebar::PANEL_SLIDE_SECONDS);
        let panel = &self.calendar.panel;
        let moving = panel.toggled.is_some_and(|at| at.elapsed() < slide);
        if self.calendar.open || (!panel.open && !moving) {
            return None;
        }
        let width = self.day_panel_width()?;
        let slot = div().flex_none().h_full().overflow_hidden().child(
            div()
                .w(dp(width))
                .h_full()
                .child(super::super::panes::embed(pane)),
        );
        if !moving {
            return Some(slot.w(dp(width)).into_any_element());
        }
        let (from, to) = if panel.open { (0., 1.) } else { (1., 0.) };
        Some(
            slot.with_animation(
                ("day-panel-width", panel.slides),
                Animation::new(slide).with_easing(sidebar::panel_ease),
                move |slot, delta| slot.w(dp(width * (from + (to - from) * delta))),
            )
            .into_any_element(),
        )
    }

    /// The button over the email that opens the panel.
    pub(in crate::app) fn day_panel_button(
        &self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let shown = self.is_day_panel_shown();
        self.calendar.is_connected().then(|| {
            icon_button(t, "day-panel")
                .id("day-panel")
                .accessibility_id("reader-day-panel")
                .press(t)
                .role(gpui::Role::Button)
                .aria_expanded(shown)
                .labelled_tip(
                    t.dark,
                    t!("shortcuts-action-day-panel"),
                    crate::shortcuts::label("day-panel"),
                )
                .when(shown, |d| d.bg(t.selected))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_day_panel(cx)))
                .into_any_element()
        })
    }

    /// The next meeting, shown over today's hours: tomorrow's first one too, near midnight.
    pub(super) fn next_meeting(&self) -> Option<Event> {
        let now = self.calendar.now();
        let today = now.date_naive();
        next_of(self.shown_events(&[today, days_away(today, 1)]), now)
    }

    pub(in crate::app) fn day_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let t = self.theme();
        let day = self.calendar.panel.day;
        let today = self.calendar.today();
        let step = |by: i64, glyph: &'static str, id: &'static str, label: SharedString| {
            icon_button(&t, glyph)
                .id(id)
                .role(gpui::Role::Button)
                .labelled_tip(t.dark, label, "")
                .press(&t)
                .on_click(cx.listener(move |this, _, _, cx| {
                    let day = days_away(this.calendar.panel.day, by);
                    this.show_panel_day(day, cx)
                }))
        };
        let title = when::day(day, when::FULL_WEEKDAY_DAY_MONTH);
        let bar = div()
            .flex()
            .flex_none()
            .items_center()
            .h(dp(crate::ui::top_bar()))
            .pl(dp(18.))
            .pr(dp(10.))
            .border_b_1()
            .border_color(t.border)
            .child(
                div()
                    .id("day-panel-title")
                    .role(gpui::Role::Heading)
                    .aria_label(title.clone())
                    .flex_1()
                    .min_w(dp(0.))
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title),
            )
            .child(step(
                -1,
                "back",
                "day-panel-before",
                t!("calendar-day-before"),
            ))
            .child(step(1, "next", "day-panel-after", t!("calendar-day-after")))
            .child(
                icon_button(&t, "x")
                    .id("day-panel-close")
                    .role(gpui::Role::Button)
                    .labelled_tip(
                        t.dark,
                        t!("calendar-close"),
                        crate::shortcuts::label("day-panel"),
                    )
                    .press(&t)
                    .on_click(cx.listener(|this, _, _, cx| this.close_day_panel(cx))),
            );
        let of_mail = self.mail_day().filter(|day| *day != today);
        let tabs = (day != today || of_mail.is_some()).then(|| {
            let mut tabs = vec![(today, None, t!("calendar-today"))];
            let shown = |day: NaiveDate| SharedString::from(when::day(day, when::WEEKDAY_DAY));
            match of_mail {
                Some(of_mail) => tabs.push((of_mail, Some("mail"), shown(of_mail))),
                None => tabs.push((day, None, shown(day))),
            }
            self.day_tabs(&t, tabs, cx)
        });
        let writing = self
            .calendar
            .form
            .as_ref()
            .is_some_and(|form| form.place == Where::Panel);
        let ask = self
            .calendar
            .solving
            .as_ref()
            .filter(|ask| ask.shown == solve::Shown::Panel)
            .and_then(|ask| self.ask_box(&t, ask, cx))
            .map(|ask| {
                div()
                    .id("day-panel-ask")
                    .flex_none()
                    .max_h(gpui::relative(0.7))
                    .overflow_y_scroll()
                    .p(dp(16.))
                    .border_b_1()
                    .border_color(t.border)
                    .child(ask)
            });
        let next = (day == today && !writing && ask.is_none())
            .then(|| self.next_meeting())
            .flatten()
            .map(|event| self.next_meeting_card(&t, &event, cx));
        let form = writing.then(|| {
            div()
                .id("day-panel-form")
                .debug_selector(|| "day-panel-form".into())
                .flex()
                .flex_col()
                .flex_none()
                .max_h(gpui::relative(0.7))
                .border_b_1()
                .border_color(t.border)
                .child(self.event_form(&t, cx))
        });
        let look = Look {
            place: Where::Panel,
            hour: HOUR,
            names: false,
        };
        let hours = self.hours_grid(&t, &[day], look, cx);
        let new = div()
            .flex()
            .flex_none()
            .px(dp(12.))
            .py(dp(9.))
            .border_t_1()
            .border_color(t.border)
            .child(
                button(&t, ButtonKind::Ghost, "", None)
                    .id("day-panel-new")
                    .a11y_button(t!("calendar-new-event"))
                    .px(dp(10.))
                    .press_soft()
                    .child(icon("plus", 14., t.text2))
                    .child(t!("calendar-new-event"))
                    .children(
                        Some(crate::shortcuts::label("new-event"))
                            .filter(|key| !key.is_empty())
                            .map(|key| kbd(&t, &key)),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.new_event(cx))),
            );
        div()
            .id("day-panel-body")
            .flex()
            .flex_col()
            .size_full()
            .border_l_1()
            .border_color(t.border)
            .bg(t.surface)
            .on_mouse_move(cx.listener(|this, event: &gpui::MouseMoveEvent, _, cx| {
                this.drag_calendar(Where::Panel, event, cx)
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.drop_calendar(cx)),
            )
            .child(bar)
            .children(tabs)
            .children(form)
            .children(ask)
            .children(next)
            .child(hours)
            .when(!writing, |d| d.child(new))
            .into_any_element()
    }

    /// Today, and the day the email is about: one press apart.
    fn day_tabs(
        &self,
        t: &Theme,
        tabs: Vec<(NaiveDate, Option<&'static str>, SharedString)>,
        cx: &mut Context<Self>,
    ) -> Div {
        let shown = self.calendar.panel.day;
        let hover = t.hover;
        div()
            .flex()
            .flex_none()
            .gap(dp(4.))
            .px(dp(12.))
            .py(dp(8.))
            .children(
                tabs.into_iter()
                    .enumerate()
                    .map(|(i, (day, glyph, label))| {
                        let on = day == shown;
                        div()
                            .id(("day-tab", i))
                            .role(gpui::Role::Tab)
                            .aria_label(label.clone())
                            .aria_selected(on)
                            .flex()
                            .items_center()
                            .gap(dp(6.))
                            .h(dp(28.))
                            .px(dp(10.))
                            .rounded(dp(8.))
                            .cursor_pointer()
                            .own_press()
                            .map(|d| {
                                if on {
                                    d.bg(t.selected).font_weight(FontWeight::MEDIUM)
                                } else {
                                    d.text_color(t.text2).hover(move |s| s.bg(hover))
                                }
                            })
                            .children(glyph.map(|glyph| icon(glyph, 13., t.text2)))
                            .child(label)
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.show_panel_day(day, cx)),
                            )
                    }),
            )
    }

    fn next_meeting_card(&self, t: &Theme, event: &Event, cx: &mut Context<Self>) -> Div {
        let left = event.start.moment() - self.calendar.now();
        let time = when::local(event.start.moment(), when::TIME);
        let said = if left > chrono::Duration::zero() {
            let soon = t!("calendar-starts-in", n = left.num_minutes());
            format!("{soon} · {time}")
        } else {
            t!("calendar-under-way").to_string()
        };
        let key = EventKey::of(event);
        let end = match &event.join {
            Some(link) => {
                let link = link.clone();
                Some(
                    button(t, ButtonKind::Primary, &t!("calendar-join"), None)
                        .id("next-meeting-join")
                        .debug_selector(|| "next-meeting-join".into())
                        .a11y_button(t!("calendar-join"))
                        .aria_description(link.clone())
                        .tooltip(tip(t.dark, link.clone(), ""))
                        .press_soft()
                        .on_click(move |_, _, cx| cx.open_url(&link))
                        .into_any_element(),
                )
            }
            None => Some(event.place.trim())
                .filter(|place| !place.is_empty())
                .map(|place| {
                    meta(place.to_string(), t.text2)
                        .debug_selector(|| "next-meeting-place".into())
                        .max_w(gpui::relative(0.45))
                        .truncate()
                        .into_any_element()
                }),
        };
        div().px(dp(14.)).pt(dp(12.)).pb(dp(4.)).child(
            div()
                .flex()
                .items_center()
                .gap(dp(10.))
                .px(dp(12.))
                .py(dp(10.))
                .rounded(dp(10.))
                .bg(t.hover)
                .border_1()
                .border_color(t.border)
                .child(
                    div()
                        .id("next-meeting")
                        .a11y_button(title_of(event))
                        .aria_description(said.clone())
                        .flex_1()
                        .min_w(dp(0.))
                        .cursor_pointer()
                        .child(
                            div()
                                .truncate()
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title_of(event)),
                        )
                        .child(meta(said, t.text2))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_event_card(key.clone(), cx)
                        })),
                )
                .children(end),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::super::book::tests::{at, event};
    use super::*;

    #[test]
    fn the_next_meeting_shows_from_half_an_hour_before_until_it_ends() {
        let review = event(("work", "team"), "review", at(22, 11, 0), at(22, 12, 0));
        let is_shown = |now| next_of(vec![review.clone()], now).is_some();
        assert!(!is_shown(at(22, 10, 29)));
        assert!(!is_shown(at(22, 10, 30) - chrono::Duration::seconds(1)));
        for now in [at(22, 10, 30), at(22, 11, 0), at(22, 11, 59)] {
            assert!(is_shown(now), "{now}");
        }
        assert!(!is_shown(at(22, 12, 0)));
        // A day away is not a meeting to go to.
        let away = event(("work", "team"), "away", at(22, 0, 0), at(23, 0, 0));
        assert!(next_of(vec![away], at(22, 10, 30)).is_none());
    }

    #[test]
    fn a_long_meeting_gives_way_to_the_next_and_one_just_begun_does_not() {
        let workshop = event(("work", "team"), "workshop", at(22, 9, 0), at(22, 13, 0));
        let review = event(("work", "team"), "review", at(22, 11, 0), at(22, 11, 30));
        let next = event(("work", "team"), "next", at(22, 11, 30), at(22, 12, 0));
        let said = |now| {
            let events = vec![workshop.clone(), review.clone(), next.clone()];
            next_of(events, now).unwrap().title
        };
        assert_eq!(said(at(22, 10, 29)), "workshop");
        assert_eq!(said(at(22, 10, 30)), "review");
        // Two minutes late, it can still be joined.
        assert_eq!(said(at(22, 11, 2)), "review");
        assert_eq!(said(at(22, 11, 20)), "next");
        assert_eq!(said(at(22, 12, 0)), "workshop");
    }

    #[test]
    fn the_panel_gets_narrower_before_an_email_does_then_goes() {
        assert_eq!(width_in(1480., 232.), Some(WIDTH));
        assert_eq!(width_in(READER_MIN + WIDTH, 0.), Some(WIDTH));
        assert_eq!(width_in(READER_MIN + 300., 0.), Some(300.));
        assert_eq!(width_in(READER_MIN + MIN_WIDTH, 0.), Some(MIN_WIDTH));
        assert_eq!(width_in(READER_MIN + MIN_WIDTH - 1., 0.), None);
        // A sidebar shown by hand takes the panel's room, never the email's.
        assert_eq!(width_in(READER_MIN + MIN_WIDTH + 100., 232.), None);
    }
}
