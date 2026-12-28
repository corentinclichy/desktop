//! The day on the desktop: what the Today widget shows of the page (`widgets`), and its links
//! back to it. It has the page's own lines, so nothing more is read or asked of the model.

use super::*;
use crate::widgets::{Content, Line, Section};

/// The most lines of a kind a widget has room for: a large one's.
const LINES: usize = 4;

/// How many of the first ones a medium widget shows.
const MEDIUM: usize = 2;

/// The link to the page, and to one of its emails with `?account=` and `&thread=`.
const LINK: &str = "nimbra://today";

/// How many times (`accounts::OPENING_LOOK`) a link that opens Nimbra waits for the kept
/// brief: 3 seconds.
const LOOKS: usize = 30;

impl Nimbra {
    /// Whether the kept brief was looked for. Until then, no brief says nothing of the day.
    pub(in crate::app) fn today_is_read(&self) -> bool {
        self.today.read
    }

    pub(in crate::app) fn today_widget(&self) -> Content {
        let mut content = Content {
            title: t!("today-title").to_string(),
            ..Content::default()
        };
        // Writing help turned off takes the page away: its lines are not left on the desktop.
        if !self.has_today() {
            content.empty = t!("widgets-today-off").to_string();
            return content;
        }
        let Some(brief) = self.todays_brief() else {
            content.empty = t!("widgets-today-not-ready").to_string();
            return content;
        };
        let nobody = if brief.items.iter().any(|item| item.section == Part::Needs) {
            t!("today-headline-over")
        } else {
            t!("today-nothing")
        };
        if brief.is_through() {
            content.empty = nobody.to_string();
            return content;
        }
        content.sections = [
            (Part::Needs, t!("today-needs"), t!("today-needs")),
            (
                Part::Waiting,
                t!("today-waiting"),
                t!("widgets-today-waiting"),
            ),
            (Part::Know, t!("today-know"), t!("today-know")),
        ]
        .into_iter()
        .filter_map(|(part, title, short)| {
            let count = brief.left(part).count();
            (count > 0).then(|| Section {
                title: title.to_string(),
                brief: short.to_string(),
                count: count.to_string(),
                lines: brief
                    .left(part)
                    .take(LINES)
                    .map(|(_, item)| line(item))
                    .collect(),
            })
        })
        .collect();
        let needs = brief.left(Part::Needs).count();
        if needs == 0 {
            content.note = nobody.to_string();
        } else if needs > MEDIUM {
            content.more = t!("widgets-today-more", count = needs - MEDIUM).to_string();
        }
        content
    }

    /// The widget's link: Nimbra in front on the page, with the email it names open beside
    /// it, as by a click on its line. False for any other.
    pub(in crate::app) fn open_today_link(&mut self, link: &str, cx: &mut Context<Self>) -> bool {
        let Some(query) = link.strip_prefix(LINK) else {
            return false;
        };
        if !query.is_empty() && !query.starts_with('?') {
            return false;
        }
        let (mut account, mut thread) = (String::new(), String::new());
        for (key, value) in url::form_urlencoded::parse(query.trim_start_matches('?').as_bytes()) {
            match &*key {
                "account" => account = value.into_owned(),
                "thread" => thread = value.into_owned(),
                _ => {}
            }
        }
        // Opened by the click, Nimbra has not read the kept brief yet: shown at once, the page
        // would have the day prepared a second time.
        cx.spawn(async move |this, cx| {
            for _ in 0..LOOKS {
                if this.read_with(cx, |this, _| this.today_is_read())? {
                    break;
                }
                cx.background_executor().timer(accounts::OPENING_LOOK).await;
            }
            this.update(cx, |this, cx| {
                this.show_today(cx);
                let item = this.todays_brief().and_then(|brief| {
                    brief.items.iter().position(|item| {
                        !thread.is_empty()
                            && item.gone.is_none()
                            && item.account == account
                            && item.thread == thread
                    })
                });
                if let Some(item) = item {
                    this.open_todays(item, Then::Read, cx);
                }
            })
        })
        .detach();
        true
    }
}

fn line(item: &Item) -> Line {
    let mut link = LINK.to_string();
    // The sample's have no ids: they open the page.
    if !item.thread.is_empty() {
        let query = url::form_urlencoded::Serializer::new(String::new())
            .append_pair("account", &item.account)
            .append_pair("thread", &item.thread)
            .finish();
        link = format!("{LINK}?{query}");
    }
    let about = if item.short.is_empty() {
        &item.subject
    } else {
        &item.short
    };
    Line {
        who: item.who.clone(),
        about: about.clone(),
        link,
    }
}
