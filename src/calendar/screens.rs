//! The calendar's screens opened directly on the sample (`NIMBRA_SCREEN`,
//! docs/development.md).

use nimbra_core::calendar::Times;

use super::solve::Gets;
use super::*;

/// The sample's invitation, which overlaps another meeting.
const CRIT: (&str, &str) = ("studio", "crit");

impl Nimbra {
    /// Opens the calendar's screen `screen`; another one is left to the others.
    pub(in crate::app) fn show_calendar_screen(&mut self, screen: &str, cx: &mut Context<Self>) {
        let beside_mail = ["calendar-panel", "calendar-invitation"];
        if !screen.starts_with("calendar") {
            return;
        }
        if beside_mail.iter().any(|name| screen.starts_with(name)) {
            return self.show_beside_mail(screen, cx);
        }
        if screen == "calendar-connect" {
            self.calendar.prefs.accounts.clear();
        }
        self.open_calendar(cx);
        match screen {
            "calendar-day" => self.set_calendar_span(Span::Day, cx),
            "calendar-month" => self.set_calendar_span(Span::Month, cx),
            "calendar-space" => {
                let space = self.settings.active_space_id().to_string();
                self.filter_calendar(Some(&space), cx);
            }
            "calendar-event" => self.calendar.card = self.sample_key(CRIT),
            "calendar-ask" => {
                self.calendar.card = self.sample_key(CRIT);
                self.solve_open_event(cx);
            }
            "calendar-form" => {
                self.new_event(cx);
                self.fill_sample_form(cx);
            }
            // An event that can go to any calendar, and one that its guests keep in its own.
            "calendar-move" | "calendar-move-guests" => {
                let is_open = screen == "calendar-move";
                self.calendar.card = self.sample_key(match is_open {
                    true => ("personal", "dentist"),
                    false => ("mira", "contract"),
                });
                self.edit_open_event(cx);
                if is_open {
                    self.choose(form::Choosing::Calendar, cx);
                }
            }
            _ => {}
        }
        cx.notify();
    }

    fn show_beside_mail(&mut self, screen: &str, cx: &mut Context<Self>) {
        match screen {
            "calendar-panel" | "calendar-panel-form" => {
                self.toggle_day_panel(cx);
                if screen == "calendar-panel-form" {
                    self.new_event(cx);
                    self.fill_sample_form(cx);
                }
            }
            _ => {
                let invitation = self.mails.iter().position(|mail| {
                    let files = &mail.header.attachments;
                    files.iter().any(|file| file.name.ends_with(".ics"))
                });
                if let Some(row) = invitation {
                    self.selected = row;
                    self.reader_idle = false;
                }
                self.read_calendars(cx);
                let asks = ["calendar-invitation-ask", "calendar-invitation-email"];
                if asks.contains(&screen)
                    && let (Some(keep), Some(moving)) = (
                        self.sample_key(CRIT),
                        self.sample_key(("mira", "pricing-review")),
                    )
                {
                    self.solve(Some((keep, Gets::Yes(Times::This))), moving, cx);
                    if screen == asks[1] {
                        self.pick_time(1, cx);
                    }
                }
            }
        }
        cx.notify();
    }

    fn sample_key(&self, (calendar, id): (&str, &str)) -> Option<EventKey> {
        let event = self
            .calendar
            .book
            .events
            .iter()
            .find(|event| event.calendar == calendar && event.id == id)?;
        Some(EventKey::of(event))
    }

    fn fill_sample_form(&mut self, cx: &mut Context<Self>) {
        let people = sample::people();
        if let Some(form) = &mut self.calendar.form {
            form.fill("Mood board review", &people[..2], cx);
        }
    }
}
