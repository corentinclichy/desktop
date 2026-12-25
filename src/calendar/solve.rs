//! Two meetings at the same time: which one moves, where to, and the email that asks for it.

use std::collections::HashSet;

use chrono::{DateTime, Duration, Local, NaiveDate};
use nimbra_core::calendar::{Answer, Event, Guest, Times, When, planning};

use super::ThreadKey;
use super::book::{Book, EventKey, Stretch};
use super::layout::zone_said;
use crate::when::{self, Pattern};

/// How many times are offered at once: keys 1, 2 and 3 pick one.
pub const CHOICES: usize = 3;

/// Where the request shows: the user reads what they send.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Shown {
    /// Beside the time picked, on the calendar's page.
    #[default]
    Page,
    /// Over the day beside the mail, where the meeting was put at another time.
    Panel,
    /// Under the invitation, in this conversation.
    Email(Option<ThreadKey>),
}

/// What the meeting that stays gets, with the other out of its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gets {
    /// A yes, to these times of it when it repeats.
    Yes(Times),
    /// The time the user put it at, on top of the other.
    Time(Stretch),
}

/// The meeting another makes room for, and what it gets.
pub type Kept = (EventKey, Gets);

/// A meeting being moved out of the way of another.
#[derive(Clone, Debug, PartialEq)]
pub struct Solving {
    /// The meeting that stays, when there is one.
    pub keep: Option<Kept>,
    pub moving: EventKey,
    pub times: Vec<Stretch>,
    pub pick: usize,
    /// The time was put there by hand, on the calendar.
    pub placed: bool,
    pub shown: Shown,
    /// What was made of the emails about them: at most one for each meeting that moves.
    pub written: Vec<Written>,
}

/// What the user or writing help made of the email about a meeting that moves.
#[derive(Clone, Debug, PartialEq)]
pub struct Written {
    pub about: EventKey,
    /// The message as they left it, in place of the one made here.
    pub words: Option<String>,
    /// Those words were for another time, and do not name the one picked since.
    pub outdated: bool,
    /// Whether it goes, once the user said so: a request does unless told otherwise, and
    /// word to the guests of the user's own meeting does not.
    pub goes: Option<bool>,
    /// The words are the help's, untouched: they are written again for another time.
    pub by_help: bool,
    /// The time the help last wrote it for, by itself, whatever came of it.
    pub helped: Option<Stretch>,
}

impl Solving {
    /// The free times closest to where `moving` is now, on days that are not `closed`.
    /// `None` when it cannot move: a whole day, or no time is free.
    pub fn new(
        book: &Book,
        keep: Option<(&Event, Gets)>,
        moving: &Event,
        now: DateTime<Local>,
        closed: impl Fn(NaiveDate) -> bool,
    ) -> Option<Self> {
        let (start, end) = (moving.start.moment(), moving.end.moment());
        if moving.start.is_day() {
            return None;
        }
        let taken = taken(book, keep);
        let times = planning::free_times(
            &taken,
            start,
            end - start,
            now + Duration::minutes(30),
            |day| book.is_day_off(day) || closed(day),
            CHOICES,
        );
        (!times.is_empty()).then(|| Solving {
            keep: keep.map(|(keep, gets)| (EventKey::of(keep), gets)),
            moving: EventKey::of(moving),
            times,
            pick: 0,
            placed: false,
            shown: Shown::Page,
            written: Vec::new(),
        })
    }

    /// `moving` put at a time by hand, before any was offered.
    pub fn placed(moving: &Event, at: Stretch, shown: Shown) -> Self {
        Solving {
            keep: None,
            moving: EventKey::of(moving),
            times: vec![at],
            pick: 0,
            placed: true,
            shown,
            written: Vec::new(),
        }
    }

    pub fn picked(&self) -> Stretch {
        self.times[self.pick.min(self.times.len() - 1)]
    }

    pub fn choose(&mut self, pick: usize) {
        if pick < self.times.len() && pick != self.pick {
            self.pick = pick;
        }
    }

    /// Put at a time of the user's own, in place of those offered.
    pub fn place(&mut self, at: Stretch) {
        self.times = vec![at];
        self.pick = 0;
        self.placed = true;
    }

    pub fn written(&self, about: &EventKey) -> Option<&Written> {
        self.written.iter().find(|written| written.about == *about)
    }

    pub fn writing(&mut self, about: &EventKey) -> &mut Written {
        let at = self.written.iter().position(|w| w.about == *about);
        let at = at.unwrap_or_else(|| {
            self.written.push(Written {
                about: about.clone(),
                words: None,
                outdated: false,
                goes: None,
                by_help: false,
                helped: None,
            });
            self.written.len() - 1
        });
        &mut self.written[at]
    }

    /// The message about a meeting, as written by the user, or by the help they asked for.
    pub fn write(&mut self, about: &EventKey, words: String) {
        let written = self.writing(about);
        written.words = Some(words);
        written.outdated = false;
        written.by_help = false;
    }

    /// Nothing is left of the message.
    pub fn is_blank(&self, about: &EventKey) -> bool {
        self.written(about)
            .and_then(|written| written.words.as_ref())
            .is_some_and(|words| words.trim().is_empty())
    }

    /// What was written names `now`, in place of `was`. When it does not say it in the words
    /// made here, it is left as it is, and is `outdated`; the help's own are let go of.
    /// `tells`: it is word to the guests, not a request.
    pub fn say_new_time(&mut self, event: &Event, was: Stretch, now: Stretch, tells: bool) {
        let said = if tells { told } else { offer };
        let about = EventKey::of(event);
        let written = self.written.iter_mut().find(|w| w.about == about);
        let Some(written) = written.filter(|_| now != was) else {
            return;
        };
        if written.by_help {
            written.words = None;
            written.by_help = false;
            written.outdated = false;
            return;
        }
        let Some(words) = written.words.as_mut() else {
            return;
        };
        let before = said(event, was);
        if words.contains(&before) {
            *words = words.replace(&before, &said(event, now));
            written.outdated = false;
        } else {
            written.outdated = true;
        }
    }

    /// What is still in the way of the time picked: the kept meeting first, which stops it.
    pub fn in_the_way<'a>(&self, book: &'a Book) -> Option<&'a Event> {
        self.met_at(book, self.picked())
    }

    /// What the meeting to move would meet between `start` and `end`.
    pub fn met_at<'a>(&self, book: &'a Book, (start, end): Stretch) -> Option<&'a Event> {
        let kept = self.kept(book).filter(|kept| {
            let (from, to) = self
                .kept_at()
                .unwrap_or_else(|| (kept.start.moment(), kept.end.moment()));
            from < end && start < to && !kept.start.is_day()
        });
        // Put at another time, it leaves the one it has.
        let leaves = self.kept_at().and_then(|_| self.kept(book));
        kept.or_else(|| {
            let moving = book.find(&self.moving);
            book.clashes(moving, When::At(start.to_utc()), When::At(end.to_utc()))
                .into_iter()
                .find(|event| leaves.is_none_or(|kept| !event.is_copy_of(kept)))
        })
    }

    pub fn kept<'a>(&self, book: &'a Book) -> Option<&'a Event> {
        self.keep.as_ref().and_then(|(keep, _)| book.find(keep))
    }

    /// The time the user put the kept meeting at, when it moves too.
    pub fn kept_at(&self) -> Option<Stretch> {
        match self.keep {
            Some((_, Gets::Time(at))) => Some(at),
            _ => None,
        }
    }

    /// Neither can be done anymore: the meeting to move is gone, or the one put in its place.
    pub fn is_over(&self, book: &Book) -> bool {
        book.find(&self.moving).is_none() || (self.kept_at().is_some() && self.kept(book).is_none())
    }

    /// The time picked still overlaps the meeting it makes room for.
    pub fn is_stuck(&self, book: &Book) -> bool {
        self.keep.is_some()
            && self
                .in_the_way(book)
                .is_some_and(|event| self.keep.as_ref().is_some_and(|(keep, _)| keep.is(event)))
    }
}

/// What takes the user's time with the meeting kept where it will be. One not answered yet
/// still holds its time.
fn taken(book: &Book, keep: Option<(&Event, Gets)>) -> Vec<Event> {
    let mut taken: Vec<Event> = book.taken().cloned().collect();
    if let Some((kept, Gets::Time((start, end)))) = keep {
        taken.retain(|event| !event.is_copy_of(kept));
        taken.push(Event {
            start: When::At(start.to_utc()),
            end: When::At(end.to_utc()),
            free: false,
            ..kept.clone()
        });
    }
    taken
}

/// Someone's first name, or the start of their address.
pub fn first_name(guest: &Guest) -> String {
    let name = guest.name.trim();
    if name.is_empty() || name.contains('@') {
        guest
            .email
            .split('@')
            .next()
            .unwrap_or_default()
            .to_string()
    } else {
        name.split_whitespace().next().unwrap_or(name).to_string()
    }
}

/// The first names of those who hear that `events` moved, each once.
pub fn told_by_moving<'a>(events: impl IntoIterator<Item = Option<&'a Event>>) -> Vec<String> {
    let mut seen = HashSet::new();
    let told = events.into_iter().flatten().flat_map(who_is_told);
    told.filter(|guest| seen.insert(guest.email.to_lowercase()))
        .map(first_name)
        .collect()
}

/// Everyone who hears of a change to `event`: its guests when it is the user's, and
/// otherwise the person who organizes it.
pub fn who_is_told(event: &Event) -> Vec<&Guest> {
    if event.mine {
        event.guests.iter().collect()
    } else {
        event.organizer.iter().collect()
    }
}

/// The words that ask for `to`, on another day or the same one.
fn offer(moving: &Event, to: Stretch) -> String {
    let time = when::local(to.0, when::TIME);
    let time = format!("{time} ({})", zone_said(to.0));
    if to.0.date_naive() == moving.start.moment().date_naive() {
        t!("calendar-ask-offer-same-day", time = time).to_string()
    } else {
        let day = when::local(to.0, when::FULL_DAY);
        t!("calendar-ask-offer", day = day, time = time).to_string()
    }
}

/// The words that say `event` is at `to` now.
fn told(event: &Event, to: Stretch) -> String {
    let time = when::local(to.0, when::TIME);
    let time = format!("{time} ({})", zone_said(to.0));
    let day = when::local(to.0, when::FULL_DAY);
    let title = event.title.as_str();
    t!("calendar-tell-moved", title = title, day = day, time = time).to_string()
}

/// The message to the guests of the user's own `event`, beside their calendar's update.
pub fn words_to_guests(event: &Event, to: Stretch, me: &str) -> String {
    let names: Vec<String> = who_is_told(event).into_iter().map(first_name).collect();
    // A longer line of names is no greeting.
    let hello = (1..=3)
        .contains(&names.len())
        .then(|| t!("calendar-ask-hello", name = names.join(", ")).to_string());
    let parts = [hello.unwrap_or_default(), told(event, to), me.to_string()];
    let parts: Vec<_> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join("\n\n")
}

/// The message that asks the organizer of `moving` for another time: a plain one, in the
/// language shown, signed `me`. It says the time zone of the time asked for: whoever reads it
/// may be in another. `by_choice`: nothing is in the way of where it is.
pub fn words(moving: &Event, to: Stretch, by_choice: bool, me: &str) -> String {
    let name = moving
        .organizer
        .as_ref()
        .map(first_name)
        .unwrap_or_default();
    let at = |at: DateTime<Local>, pattern: Pattern| when::local(at, pattern);
    let start = moving.start.moment();
    let (then_day, then) = (at(start, when::FULL_DAY), at(start, when::TIME));
    let ask = if by_choice {
        t!(
            "calendar-ask-planned",
            title = moving.title.as_str(),
            day = then_day,
            time = then
        )
    } else if moving.answer == Some(Answer::Waiting) {
        t!(
            "calendar-ask-invited",
            title = moving.title.as_str(),
            day = then_day,
            time = then
        )
    } else {
        t!(
            "calendar-ask-accepted",
            title = moving.title.as_str(),
            day = then_day,
            time = then
        )
    };
    let offer = offer(moving, to);
    let hello = t!("calendar-ask-hello", name = name);
    let thanks = t!("calendar-ask-thanks");
    // With nobody to sign it, it ends there.
    let thanks = if me.is_empty() {
        thanks.trim_end_matches([',', '，', '、'])
    } else {
        thanks.as_ref()
    };
    [
        hello.to_string(),
        format!("{ask} {offer}"),
        format!("{thanks}\n{me}").trim().to_string(),
    ]
    .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::super::book::tests::{at, calendar, event};
    use super::*;

    fn book() -> Book {
        let mut crit = event(
            ("work", "team"),
            "Design crit",
            at(24, 14, 0),
            at(24, 15, 0),
        );
        crit.mine = false;
        crit.answer = Some(Answer::Waiting);
        let mut pricing = event(("work", "team"), "Pricing", at(24, 14, 30), at(24, 15, 0));
        pricing.mine = false;
        pricing.answer = Some(Answer::Yes);
        pricing.organizer = Some(Guest {
            email: "jonah@example.com".into(),
            name: "Jonah Reyes".into(),
            ..Guest::default()
        });
        Book {
            calendars: vec![calendar("work", "team")],
            events: vec![crit, pricing],
        }
    }

    #[test]
    fn a_meeting_moves_to_the_closest_time_that_leaves_the_other_its_room() {
        let book = book();
        let solving = Solving::new(
            &book,
            Some((&book.events[0], Gets::Yes(Times::This))),
            &book.events[1],
            at(22, 10, 24),
            |_| false,
        )
        .unwrap();
        // Never over the meeting it makes room for, though that one is not answered yet.
        let starts: Vec<_> = solving.times.iter().map(|(start, _)| *start).collect();
        assert_eq!(starts, [at(24, 13, 30), at(24, 15, 0), at(24, 16, 0)]);
        assert_eq!(solving.picked().0, at(24, 13, 30));
        assert!(!solving.is_stuck(&book) && solving.in_the_way(&book).is_none());
    }

    #[test]
    fn no_time_is_offered_on_a_day_that_is_not_known() {
        let book = book();
        let around = |closed: fn(NaiveDate) -> bool| {
            Solving::new(&book, None, &book.events[1], at(22, 10, 24), closed)
        };
        let solving = around(|day| day == at(24, 0, 0).date_naive()).unwrap();
        assert!(
            solving
                .times
                .iter()
                .all(|(start, _)| { start.date_naive() != at(24, 0, 0).date_naive() })
        );
        assert_eq!(around(|_| true), None);
    }

    #[test]
    fn a_time_put_over_the_meeting_kept_stops_it() {
        let book = book();
        let mut solving = Solving::new(
            &book,
            Some((&book.events[0], Gets::Yes(Times::This))),
            &book.events[1],
            at(22, 10, 24),
            |_| false,
        )
        .unwrap();
        solving.write(&EventKey::of(&book.events[1]), "Hello".into());
        solving.place((at(24, 13, 45), at(24, 14, 15)));
        assert!(solving.is_stuck(&book));
        solving.place((at(24, 15, 0), at(24, 15, 30)));
        assert!(!solving.is_stuck(&book));
    }

    #[test]
    fn a_time_says_what_the_meeting_would_meet_there() {
        let mut book = book();
        // Its own time is free; Design crit, once accepted, has 14:00 to 15:00.
        book.events[0].answer = Some(Answer::Yes);
        let at_nine = (at(24, 9, 0), at(24, 9, 30));
        let mut solving = Solving::placed(&book.events[1], at_nine, Shown::Page);
        let met = |solving: &Solving, hour, minute| {
            let start = at(24, hour, minute);
            let met = solving.met_at(&book, (start, start + Duration::minutes(30)));
            met.map(|event| event.title.clone())
        };
        let crit = Some(book.events[0].title.clone());
        assert_eq!(met(&solving, 14, 0), crit);
        assert_eq!(met(&solving, 15, 0), None);
        // With the crit put elsewhere, its time is free, and the other is taken.
        let elsewhere = Gets::Time((at(24, 16, 0), at(24, 17, 0)));
        solving.keep = Some((EventKey::of(&book.events[0]), elsewhere));
        assert_eq!(met(&solving, 14, 0), None);
        assert_eq!(met(&solving, 16, 30), crit);
    }

    #[test]
    fn what_the_user_wrote_stays_when_the_time_changes() {
        let book = book();
        let moving = &book.events[1];
        let at = |hour| (at(24, hour, 0), at(24, hour, 30));
        let key = EventKey::of(moving);
        let mut solving = Solving::placed(moving, at(16), Shown::Page);
        let left = |solving: &Solving| {
            let written = solving.written(&key).unwrap();
            (written.words.clone().unwrap_or_default(), written.outdated)
        };
        solving.write(
            &key,
            format!("{}\n\nSorry!", words(moving, at(16), false, "Mira")),
        );
        solving.place(at(17));
        solving.say_new_time(moving, at(16), at(17), false);
        let (said, outdated) = left(&solving);
        assert_eq!(
            said,
            format!("{}\n\nSorry!", words(moving, at(17), false, "Mira"))
        );
        assert!(!outdated);
        // In words of the user's own, the time is theirs to change.
        solving.write(&key, "Could we do 5 PM?".into());
        solving.place(at(15));
        solving.say_new_time(moving, at(17), at(15), false);
        assert_eq!(left(&solving), ("Could we do 5 PM?".into(), true));
        solving.write(&key, " \n".into());
        assert!(solving.is_blank(&key) && !left(&solving).1);
        // The help's own words are not patched: they are written again.
        solving.writing(&key).by_help = true;
        solving.say_new_time(moving, at(15), at(16), false);
        assert_eq!(solving.written(&key).unwrap().words, None);
    }

    #[test]
    fn the_message_names_the_meeting_and_the_time_asked_for() {
        let book = book();
        let said = words(
            &book.events[1],
            (at(24, 16, 0), at(24, 16, 30)),
            false,
            "Mira",
        );
        assert!(said.starts_with("Hi Jonah,"), "{said}");
        assert!(said.contains("“Pricing”"), "{said}");
        let time = when::local(at(24, 16, 0), when::TIME);
        let zone = zone_said(at(24, 16, 0));
        assert!(said.contains(&format!("{time} ({zone})")), "{said}");
        assert!(said.ends_with("Mira"), "{said}");
        let another_day = words(
            &book.events[1],
            (at(28, 9, 0), at(28, 9, 30)),
            false,
            "Mira",
        );
        assert!(another_day.contains(&when::local(at(28, 9, 0), when::FULL_DAY)));
    }

    #[test]
    fn a_first_name_is_found_in_a_name_or_an_address() {
        let guest = |name: &str| Guest {
            email: "ana@example.com".into(),
            name: name.into(),
            ..Guest::default()
        };
        assert_eq!(first_name(&guest("Ana Petrović")), "Ana");
        assert_eq!(first_name(&guest("")), "ana");
        assert_eq!(first_name(&guest("ana@example.com")), "ana");
    }

    #[test]
    fn those_told_are_the_guests_of_the_users_own_event_or_the_organizer() {
        let mut book = book();
        assert_eq!(who_is_told(&book.events[1])[0].name, "Jonah Reyes");
        book.events[1].mine = true;
        assert!(who_is_told(&book.events[1]).is_empty());
    }
}
