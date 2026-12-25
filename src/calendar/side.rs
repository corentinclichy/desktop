//! The sidebar on the calendar's page: the way back to the mail, a small month to go
//! anywhere, and the calendars, shown or hidden.

use std::rc::Rc;

use nimbra_core::calendar::Account;

use super::layout::{first_of_month, months_away};
use super::*;
use crate::when;

/// What picking a day does, and what turning to another month does.
pub type OnDay = Rc<dyn Fn(&mut Nimbra, NaiveDate, &mut Context<Nimbra>)>;
pub type OnMonth = OnDay;

/// A month of small days, to pick one from.
pub struct MiniMonth {
    pub id: &'static str,
    pub month: NaiveDate,
    /// The days marked: the ones the page shows, or the one picked.
    pub picked: (NaiveDate, NaiveDate),
    pub on_day: OnDay,
    pub on_month: OnMonth,
}

/// A calendar's box: its colour when it shows, only its edge when it does not.
pub fn tick(t: &Theme, tone: Hsla, on: bool) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(14.))
        .rounded(dp(4.))
        .border_1()
        .border_color(tone)
        .when(on, |d| {
            let ink = if tone.l > 0.72 {
                t.sidebar
            } else {
                gpui::white()
            };
            d.bg(tone).child(icon("check", 10., Hsla { a: 1., ..ink }))
        })
}

impl Nimbra {
    pub(super) fn mini_month(&self, t: &Theme, month: MiniMonth, cx: &mut Context<Self>) -> Div {
        use chrono::Datelike as _;
        const DAY: f32 = 28.;
        let MiniMonth {
            id,
            month,
            picked,
            on_day,
            on_month,
        } = month;
        let days = layout::month(month, when::week_start(), Some(6));
        let today = self.calendar.today();
        let hover = t.hover;
        let turn = |by: i32, glyph: &'static str, name: &'static str, label: SharedString| {
            let on_month = on_month.clone();
            let to = months_away(month, by);
            icon_button(t, glyph)
                .size(dp(26.))
                .id((id, usize::from(by > 0)))
                .debug_selector(move || name.into())
                .a11y_button(label)
                .press(t)
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    on_month(this, to, cx)
                }))
        };
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .h(dp(28.))
                    .pl(dp(8.))
                    .child(
                        div()
                            .flex_1()
                            .min_w(dp(0.))
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(when::day(month, when::MONTH_YEAR)),
                    )
                    .child(turn(
                        -1,
                        "back",
                        "month-before",
                        t!("calendar-month-before"),
                    ))
                    .child(turn(1, "next", "month-after", t!("calendar-month-after"))),
            )
            .child(
                div()
                    .flex()
                    .h(dp(20.))
                    .items_center()
                    .children(days.iter().take(7).map(|day| {
                        let name: String = grid::short_weekday(*day).chars().take(1).collect();
                        div()
                            .flex()
                            .flex_1()
                            .justify_center()
                            .child(overline(name.to_uppercase(), t.text3))
                    })),
            )
            .children(days.chunks(7).enumerate().map(|(row, week)| {
                let marked = week
                    .iter()
                    .any(|day| *day >= picked.0 && *day <= picked.1 && picked.0 != picked.1);
                div()
                    .flex()
                    .h(dp(DAY))
                    .items_center()
                    .when(marked, |d| {
                        d.child(
                            div()
                                .absolute()
                                .left_0()
                                .right_0()
                                .h(dp(DAY - 2.))
                                .rounded(dp(7.))
                                .bg(t.hover),
                        )
                    })
                    .relative()
                    .children(week.iter().enumerate().map(|(i, &day)| {
                        let on_day = on_day.clone();
                        let is_today = day == today;
                        let is_picked = picked.0 == picked.1 && day == picked.0;
                        let out = first_of_month(day) != month;
                        div().relative().flex().flex_1().justify_center().child(
                            div()
                                .id((id, 10 + row * 7 + i))
                                .a11y_button(when::day(day, when::FULL_DAY))
                                .aria_selected(is_picked)
                                .flex()
                                .items_center()
                                .justify_center()
                                .size(dp(24.))
                                .rounded_full()
                                .cursor_pointer()
                                .own_press()
                                .text_size(dp(12.))
                                .map(|d| match (is_today, is_picked) {
                                    (true, _) => d
                                        .bg(grid::accent())
                                        .text_color(crate::theme::primary_words())
                                        .font_weight(FontWeight::SEMIBOLD),
                                    (_, true) => d
                                        .border_1()
                                        .border_color(t.violet)
                                        .font_weight(FontWeight::SEMIBOLD),
                                    _ => d
                                        .text_color(if out { t.text3 } else { t.text })
                                        .hover(move |s| s.bg(hover)),
                                })
                                .child(day.day().to_string())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    cx.stop_propagation();
                                    on_day(this, day, cx)
                                })),
                        )
                    }))
            }))
    }

    /// Under the search field on the calendar's page, in place of the mailboxes.
    pub(in crate::app) fn calendar_side(
        &self,
        t: &Theme,
        cursor: &Option<SidebarRow>,
        cx: &mut Context<Self>,
    ) -> Div {
        let days = self.calendar.days();
        let picked = match self.calendar.prefs.span {
            Span::Month => (self.calendar.day, self.calendar.day),
            _ => (
                days.first().copied().unwrap_or(self.calendar.day),
                days.last().copied().unwrap_or(self.calendar.day),
            ),
        };
        let month = MiniMonth {
            id: "side-month",
            month: self
                .calendar
                .side_month
                .unwrap_or_else(|| first_of_month(self.calendar.day)),
            picked,
            on_day: Rc::new(|this, day, cx| {
                this.calendar.turn_page(cx);
                this.calendar.page_hours.show_from_morning();
                this.show_day(day, cx);
            }),
            on_month: Rc::new(|this, month, cx| {
                this.calendar.side_month = Some(month);
                cx.notify();
            }),
        };
        div()
            .flex()
            .flex_col()
            .flex_none()
            .child(self.mini_month(t, month, cx).mt(dp(10.)))
            .children(self.calendar_groups(t, cursor, cx))
            .when(self.calendar.is_connected(), |d| {
                d.child(
                    meta(t!("calendar-hidden-show-busy"), t.text2)
                        .px(dp(10.))
                        .pt(dp(10.)),
                )
                .child(self.add_calendar_row(t, cursor, cx))
            })
    }

    /// Under the calendars: a new one, or another account (`manage`).
    fn add_calendar_row(
        &self,
        t: &Theme,
        cursor: &Option<SidebarRow>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let hover = t.hover;
        let row = div()
            .id("calendar-add")
            .a11y_button(t!("calendar-add"))
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(10.))
            .h(dp(30.))
            .mt(dp(6.))
            .mb(dp(12.))
            .px(dp(10.))
            .rounded(dp(8.))
            .cursor_pointer()
            .own_press()
            .hover(move |s| s.bg(hover))
            .press(t)
            .text_color(t.text2)
            .child(icon("plus", 14., t.text2))
            .child(t!("calendar-add"))
            .on_click(cx.listener(|this, _, _, cx| this.go_to_row(SidebarRow::AddCalendar, cx)));
        let row = self.keyed_row(row, cursor, &SidebarRow::AddCalendar);
        self.cursor_on(row, t, cursor, SidebarRow::AddCalendar, false, 8.)
    }

    /// The calendars the view is about, by the account they are in.
    fn listed_calendars(&self) -> Vec<(&Account, Vec<&Calendar>)> {
        let spaces = self.calendar_spaces();
        let view = View {
            prefs: &self.calendar.prefs,
            id: self.calendar_view_id(),
            spaces: &spaces,
        };
        let accounts = self.calendar.prefs.accounts.iter();
        accounts
            .map(|account| {
                let calendars = self.calendar.book.calendars.iter();
                let listed = calendars
                    .filter(|calendar| calendar.account == account.id && view.lists(calendar))
                    .collect();
                (account, listed)
            })
            .filter(|(_, listed): &(_, Vec<_>)| !listed.is_empty())
            .collect()
    }

    /// The rows the arrows walk under the calendar's own, as `calendar_side` draws them.
    pub(in crate::app) fn calendar_side_rows(&self) -> Vec<SidebarRow> {
        if !self.on_calendar() || !self.calendar.is_connected() {
            return Vec::new();
        }
        self.listed_calendars()
            .into_iter()
            .flat_map(|(_, listed)| listed)
            .map(row_of)
            .chain([SidebarRow::AddCalendar])
            .collect()
    }

    /// The calendars of the view, under the account they are in, whose Space is told by its
    /// icon while every Space shows.
    fn calendar_groups(
        &self,
        t: &Theme,
        cursor: &Option<SidebarRow>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let spaces = self.calendar_spaces();
        let together = self.calendar_view_id() == ALL_SPACES;
        let mut rows = Vec::new();
        let mut n = 0;
        for (account, listed) in self.listed_calendars() {
            let space = together
                .then(|| spaces.get(&account.id))
                .flatten()
                .and_then(|id| self.settings.spaces.iter().find(|space| space.id == *id));
            rows.push(
                div()
                    .flex()
                    .items_center()
                    .gap(dp(6.))
                    .px(dp(10.))
                    .pt(dp(14.))
                    .pb(dp(4.))
                    .children(
                        space.map(|space| super::super::spaces::space_glyph(space, 12., t.text2)),
                    )
                    .child(
                        meta(account.email.clone(), t.text2)
                            .min_w(dp(0.))
                            .truncate(),
                    )
                    .id(("calendar-account", n))
                    .role(gpui::Role::Group)
                    .aria_label(account.email.clone())
                    .map(|d| {
                        self.with_calendar_menu(d, About::Account(account.id.clone()), false, cx)
                    })
                    .into_any_element(),
            );
            for calendar in listed {
                let row = self.calendar_row(t, calendar, n, cx);
                let place = row_of(calendar);
                let about = About::Calendar(calendar.account.clone(), calendar.id.clone());
                let keyed = cursor.as_ref() == Some(&place);
                let row = self.with_calendar_menu(row, about, keyed, cx);
                let row = self.keyed_row(row, cursor, &place);
                let row = self.cursor_on(row, t, cursor, place, false, 8.);
                rows.push(row.into_any_element());
                n += 1;
            }
        }
        rows
    }

    fn calendar_row(
        &self,
        t: &Theme,
        calendar: &Calendar,
        i: usize,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let on = self.calendar.prefs.shows(self.calendar_view_id(), calendar);
        let tone = self.calendar_color(t, Some(calendar));
        let hover = t.hover;
        let place = row_of(calendar);
        div()
            .id(("calendar-row", i))
            .role(gpui::Role::CheckBox)
            .aria_label(calendar.name.clone())
            .aria_toggled(if on {
                gpui::Toggled::True
            } else {
                gpui::Toggled::False
            })
            .flex()
            .flex_none()
            .items_center()
            .gap(dp(10.))
            .h(dp(30.))
            .px(dp(10.))
            .rounded(dp(8.))
            .cursor_pointer()
            .own_press()
            .hover(move |s| s.bg(hover))
            .press(t)
            .child(tick(t, tone, on))
            .child(
                div()
                    .min_w(dp(0.))
                    .truncate()
                    .text_color(if on { t.text } else { t.text2 })
                    .child(calendar.name.clone()),
            )
            .on_click(cx.listener(move |this, _, _, cx| this.go_to_row(place.clone(), cx)))
    }
}

/// A calendar's row in the sidebar.
fn row_of(calendar: &Calendar) -> SidebarRow {
    SidebarRow::OneCalendar {
        account: calendar.account.clone(),
        id: calendar.id.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_month_is_always_six_weeks() {
        for month in 1..=12 {
            let first = NaiveDate::from_ymd_opt(2027, month, 1).unwrap();
            let days = layout::month(first, chrono::Weekday::Mon, Some(6));
            assert_eq!(days.len(), 42);
            assert!(days.contains(&first));
            assert_eq!(days[7], layout::days_away(days[0], 7));
        }
    }
}
