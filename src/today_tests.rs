use super::super::app_tests::{inbox, signed_in};
use super::*;
use nimbra_core::testing::Fake;

fn at(day: u32, hour: u32) -> chrono::NaiveDateTime {
    NaiveDate::from_ymd_opt(2026, 12, day)
        .and_then(|d| d.and_hms_opt(hour, 0, 0))
        .expect("a time")
}

#[test]
fn the_day_is_prepared_once_after_five() {
    let never = (None, 0, None);
    let (yesterday, today) = (at(27, 0).date(), at(28, 0).date());
    assert!(!is_due(at(28, 4), yesterday, never));
    assert!(is_due(at(28, 5), yesterday, never));
    assert!(
        is_due(at(28, 16), NaiveDate::default(), never),
        "the computer woke late"
    );
    assert!(!is_due(at(28, 9), today, never));
}

#[test]
fn a_failure_is_tried_once_more_after_a_while() {
    let (yesterday, today) = (at(27, 0).date(), at(28, 0).date());
    let failed =
        |times: u8, minutes: u64| (Some(today), times, Some(Duration::from_secs(minutes * 60)));
    assert!(!is_due(at(28, 9), yesterday, failed(1, 1)));
    assert!(is_due(at(28, 9), yesterday, failed(1, 5)));
    assert!(!is_due(at(28, 9), yesterday, failed(2, 60)));
    assert!(is_due(at(29, 9), yesterday, failed(2, 60)), "a new day");
}

#[test]
fn another_provider_is_asked_about_again() {
    let mut settings = ai_settings::Settings::default();
    let plan = Plan {
        mode: Some(Mode::EveryMorning),
        whom: whom(&settings),
        day: NaiveDate::default(),
    };
    assert_eq!(plan.agreed(&settings), Some(Mode::EveryMorning));
    settings.provider = ai_settings::Provider::OpenAi;
    assert_eq!(plan.agreed(&settings), None);
    settings.provider = ai_settings::Provider::Custom;
    settings.custom_base = "https://a.example.com".into();
    let custom = whom(&settings);
    settings.custom_base = "https://b.example.com".into();
    assert_ne!(custom, whom(&settings));
}

#[test]
fn newsletters_stay_out_and_notifications_do_not() {
    let labels = |l: &[&str]| l.iter().map(|l| l.to_string()).collect::<Vec<_>>();
    assert!(is_newsletter(
        &labels(&["INBOX", "CATEGORY_PROMOTIONS"]),
        false
    ));
    assert!(is_newsletter(&labels(&["INBOX"]), true));
    assert!(!is_newsletter(
        &labels(&["INBOX", "CATEGORY_UPDATES"]),
        true
    ));
    assert!(!is_newsletter(&labels(&["INBOX"]), false));
}

fn received(who: &str) -> Found {
    Found {
        account: "a".into(),
        thread: who.into(),
        address: format!("{who}@example.com"),
        at_ms: 1,
        candidate: Candidate {
            kind: Kind::Received,
            who: who.into(),
            subject: "Hello".into(),
            text: String::new(),
        },
    }
}

#[test]
fn what_the_model_leaves_out_is_counted() {
    let gathered = Gathered {
        found: vec![received("mira"), received("bo"), received("li")],
        newsletters: 4,
        others: 2,
        missing: Vec::new(),
    };
    let sorted = brief::Sorted {
        needs: vec![brief::Line {
            at: 1,
            text: "bo asks.".into(),
            short: "Contract to sign".into(),
        }],
        ..Default::default()
    };
    let brief = brief_of(gathered, sorted, Local::now());
    assert_eq!(brief.items.len(), 1);
    assert_eq!(brief.items[0].thread, "bo");
    assert_eq!(brief.items[0].short, "Contract to sign");
    assert_eq!((brief.newsletters, brief.others), (4, 4));
}

#[test]
fn the_page_counts_people_not_emails() {
    let mut brief = sample();
    assert_eq!(brief.people(), 4);
    brief.items[1].address = brief.items[0].address.to_uppercase();
    assert_eq!(brief.people(), 3);
    brief.items[2].gone = Some(Gone::Said);
    assert_eq!((brief.people(), brief.dealt_with()), (2, 1));
    assert!(!brief.order().contains(&2));
}

/// With nothing to do, what is waited for and good to know shows without another click.
#[test]
fn the_sky_has_the_whole_page_only_with_no_line_left() {
    let mut brief = sample();
    for item in &mut brief.items {
        if item.section == Part::Needs {
            item.gone = Some(Gone::Said);
        }
    }
    assert!(brief.left(Part::Needs).next().is_none() && !brief.is_through());
    for item in &mut brief.items {
        item.gone = Some(Gone::Said);
    }
    assert!(brief.is_through());
    assert!(Brief::default().is_through());
}

#[test]
fn what_is_kept_reads_back() {
    let brief = sample();
    let kept = serde_json::to_string(&brief).expect("written");
    assert!(kept.contains("\"2025-11-20\""));
    assert_eq!(serde_json::from_str::<Brief>(&kept).expect("read"), brief);
    assert_eq!(
        serde_json::from_str::<Plan>("{}").expect("read"),
        Plan::default()
    );
}

#[test]
fn a_brief_asked_for_at_night_is_the_day_before() {
    let night = day_of(at(28, 1));
    assert_eq!(night, at(27, 0).date());
    assert!(is_due(at(28, 7), night, (None, 0, None)));
}

fn source(fake: &Arc<Fake>) -> Source {
    Source {
        account: "a".into(),
        email: "me@example.com".into(),
        client: Some(fake.clone()),
        store: Some(Arc::new(Store::temp())),
        own: vec!["me@example.com".into()],
    }
}

#[test]
fn only_recent_mail_from_people_is_read() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("mira", &["INBOX"], now - HOUR));
    fake.add(Fake::thread("old", &["INBOX"], now - 20 * DAY));
    fake.add(Fake::thread(
        "news",
        &["INBOX", "CATEGORY_PROMOTIONS"],
        now - HOUR,
    ));
    fake.add(Fake::thread(
        "list",
        &["INBOX", "CATEGORY_FORUMS"],
        now - HOUR,
    ));
    let mut answered = Fake::thread("answered", &["INBOX", "SENT"], now - HOUR);
    answered.sender_address = "me@example.com".into();
    fake.add(answered);
    let mut read = Vec::new();
    let all = gather(&[source(&fake)], now, 24, &Cancel::new(), |subject| {
        read.push(subject.to_string())
    })
    .expect("read");
    let found: Vec<&str> = all.found.iter().map(|f| f.thread.as_str()).collect();
    assert_eq!(found, ["mira"]);
    assert_eq!(read, ["Subject mira"]);
    assert_eq!((all.newsletters, all.others), (1, 1));
    assert!(all.missing.is_empty());
}

#[test]
fn mail_blocked_or_waiting_in_gatekeeper_is_never_read() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    fake.add(Fake::thread("mira", &["INBOX"], now - HOUR));
    let mut ad = Fake::thread("ad", &["INBOX"], now - HOUR);
    ad.sender_address = "ads@spam.example".into();
    ad.senders = vec![ad.sender_address.clone()];
    fake.add(ad);
    let source = source(&fake);
    let found = |source: &Source| {
        let mut read = Vec::new();
        gather(
            std::slice::from_ref(source),
            now,
            24,
            &Cancel::new(),
            |subject| read.push(subject.to_string()),
        )
        .expect("read");
        read.sort();
        read
    };
    assert_eq!(found(&source), ["Subject ad", "Subject mira"]);
    let store = source.store.as_ref().expect("a store");
    assert!(crate::blocking::set(store, "ads@spam.example", true).unwrap());
    assert_eq!(found(&source), ["Subject mira"]);
    // Gatekeeper on since before it came: nobody has decided about its sender yet.
    nimbra_core::screener::set_on(store, true, now - 2 * HOUR).unwrap();
    assert!(found(&source).is_empty());
}

/// Again, Try again: whichever way it is asked for, another provider is asked about first.
#[test]
fn nothing_is_prepared_with_a_provider_not_agreed_to() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let asks = |cx: &mut gpui::VisualTestContext, whom: String| {
        nimbra.update(cx, |n, cx| {
            n.today.plan.mode = Some(Mode::EveryMorning);
            n.today.plan.whom = whom;
            n.today.state = State::Rest;
            n.prepare_today(false, cx);
            matches!(n.today.state, State::Asking)
        })
    };
    assert!(asks(cx, "someone-else ".into()));
    assert!(!asks(cx, whom(&ai_settings::load())));
}

#[test]
fn agreeing_to_another_provider_prepares_the_page_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    prepared(&nimbra, cx);
    let prepares = |cx: &mut gpui::VisualTestContext, whom: String| {
        nimbra.update(cx, |n, cx| {
            n.today.plan.mode = Some(Mode::EveryMorning);
            n.today.plan.whom = whom;
            n.today.state = State::Asking;
            assert!(n.todays_brief().is_some());
            n.agree_today(Some(Mode::EveryMorning), cx);
            matches!(n.today.state, State::Preparing { .. })
        })
    };
    assert!(prepares(cx, "someone-else ".into()));
    // Only how often was changed: the page is there already.
    assert!(!prepares(cx, whom(&ai_settings::load())));
}

#[test]
fn only_a_local_model_is_asked_again_when_its_answer_is_unreadable() {
    let asked = |local: bool, error: AiError| {
        let mut steady = Vec::new();
        let request = brief::request(&[], "Thursday", "English", 100);
        let answer = ask_again(request, local, |request| {
            steady.push(request.steady);
            Err(error)
        });
        assert_eq!(answer, Err(error));
        steady
    };
    assert_eq!(asked(true, AiError::BadAnswer), [true, false]);
    assert_eq!(asked(false, AiError::BadAnswer), [true]);
    assert_eq!(asked(true, AiError::TooLong), [true]);
}

#[test]
fn an_account_that_is_away_is_named_and_none_at_all_fails() {
    let now = chrono::Utc::now().timestamp_millis();
    let away = || Source {
        client: None,
        email: "away@example.com".into(),
        ..source(&inbox())
    };
    let all = gather(&[source(&inbox()), away()], now, 24, &Cancel::new(), |_| {}).expect("read");
    assert_eq!(all.missing, ["away@example.com"]);
    let none = gather(&[away()], now, 24, &Cancel::new(), |_| {});
    assert_eq!(none.err(), Some(AiError::Unreachable));
    let stopped = Cancel::new();
    stopped.cancel();
    let none = gather(&[source(&inbox())], now, 24, &stopped, |_| {});
    assert_eq!(none.err(), Some(AiError::Cancelled));
}

/// A brief of the test inbox's three conversations, prepared by itself.
fn prepared(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) {
    nimbra.update(cx, |n, cx| {
        let item = |thread: &str, part| Item {
            section: part,
            account: n.account_id.clone(),
            thread: thread.into(),
            who: thread.into(),
            address: format!("{thread}@example.com"),
            line: format!("{thread} asks."),
            short: format!("{thread} in short"),
            subject: String::new(),
            at_ms: 4_000,
            gone: None,
        };
        n.today.brief = Some(Brief {
            day: n.today_date(),
            items: vec![
                item("t1", Part::Needs),
                item("t2", Part::Needs),
                item("t3", Part::Know),
            ],
            ..Default::default()
        });
        n.today.to_show = true;
        n.watch_today(cx);
    });
    cx.run_until_parked();
}

fn left(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext) -> Vec<usize> {
    nimbra.read_with(cx, |n, _| n.todays_brief().expect("a brief").order())
}

#[test]
fn the_page_opens_by_itself_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    prepared(&nimbra, cx);
    assert!(nimbra.read_with(cx, |n, _| n.today.covers()));
    // Left for the inbox, it does not come back.
    nimbra.update(cx, |n, cx| {
        n.select_mailbox(View::Inbox, cx);
        n.watch_today(cx);
    });
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.today.is_open()));
}

#[test]
fn the_page_waits_for_the_message_being_written() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    nimbra.update(cx, |n, cx| n.open_compose(ComposeKind::New, cx));
    cx.run_until_parked();
    prepared(&nimbra, cx);
    nimbra.read_with(cx, |n, _| {
        assert!(!n.today.is_open() && n.today.to_show && n.compose.is_some());
    });
}

#[test]
fn done_archives_the_email_and_undo_brings_both_back() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    prepared(&nimbra, cx);
    let inbox = |fake: &Fake| fake.labels_of("t1").iter().any(|l| l == "INBOX");
    nimbra.update(cx, |n, cx| n.put_away_todays(0, true, cx));
    cx.run_until_parked();
    assert_eq!(left(&nimbra, cx), [1, 2]);
    assert!(!inbox(&fake));
    nimbra.update(cx, |n, cx| assert!(n.undo_today(cx)));
    cx.run_until_parked();
    assert_eq!(left(&nimbra, cx), [0, 1, 2]);
    assert!(inbox(&fake));
    // Not important: the line alone.
    nimbra.update(cx, |n, cx| n.put_away_todays(0, false, cx));
    cx.run_until_parked();
    assert_eq!(left(&nimbra, cx), [1, 2]);
    assert!(inbox(&fake));
}

#[test]
fn an_email_opens_beside_the_page_and_done_there_takes_its_line() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    prepared(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.open_todays(1, Then::Read, cx));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.today.is_open() && n.today.beside());
        assert_eq!(n.mails[n.selected].id.as_deref(), Some("t2"));
    });
    nimbra.update(cx, |n, cx| n.mark_done(cx));
    cx.run_until_parked();
    assert_eq!(left(&nimbra, cx), [0, 2]);
    assert!(nimbra.read_with(cx, |n, _| n.today.covers()));
    nimbra.update(cx, |n, cx| n.undo(cx));
    cx.run_until_parked();
    assert_eq!(left(&nimbra, cx), [0, 1, 2]);
}

#[test]
fn preparing_again_closes_the_email_beside_the_page() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    prepared(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.open_todays(1, Then::Read, cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.today.beside() && !n.reader_idle));
    nimbra.update(cx, |n, cx| n.prepare_today(false, cx));
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.today.covers() && n.reader_idle));
}

#[test]
fn keys_on_the_page_never_reach_the_list_under_it() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    prepared(&nimbra, cx);
    for keys in ["e", "#", "s", "space"] {
        cx.simulate_keystrokes(keys);
    }
    cx.run_until_parked();
    assert_eq!(left(&nimbra, cx), [0, 1, 2]);
    for thread in ["t1", "t2", "t3"] {
        let labels = fake.labels_of(thread);
        assert!(labels.iter().any(|l| l == "INBOX"), "{thread}: {labels:?}");
        assert!(!labels.iter().any(|l| l == "STARRED"), "{thread}");
    }
    // The second line, done.
    cx.simulate_keystrokes("j j e");
    cx.run_until_parked();
    assert_eq!(left(&nimbra, cx), [0, 2]);
}

#[test]
fn today_and_subscriptions_leave_each_other() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    prepared(&nimbra, cx);
    nimbra.update(cx, |n, cx| {
        assert!(n.today.is_open());
        n.show_subscriptions(cx);
        assert!(n.subscriptions.is_open() && !n.today.is_open());
        // Prepared again by itself, the day takes the page's place.
        n.today.to_show = true;
        n.watch_today(cx);
        assert!(n.today.is_open() && !n.subscriptions.is_open());
    });
}

/// What the desktop widget has, by section: its title, its count, and who is in it.
#[cfg(target_os = "macos")]
fn on_the_desktop(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
) -> Vec<(String, String, Vec<String>)> {
    let content = nimbra.read_with(cx, |n, _| n.today_widget());
    let sections = content.sections.into_iter();
    sections
        .map(|s| {
            let who = s.lines.into_iter().map(|line| line.who).collect();
            (s.title, s.count, who)
        })
        .collect()
}

#[cfg(target_os = "macos")]
#[test]
fn the_widget_has_the_lines_left_on_the_page_and_no_other() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let content = nimbra.read_with(cx, |n, _| n.today_widget());
    assert!(content.sections.is_empty() && !content.empty.is_empty());
    prepared(&nimbra, cx);
    let row = |title: &str, count: &str, who: &[&str]| {
        let who = who.iter().map(|w| w.to_string()).collect::<Vec<_>>();
        (title.to_string(), count.to_string(), who)
    };
    assert_eq!(
        on_the_desktop(&nimbra, cx),
        [
            row("Needs you", "2", &["t1", "t2"]),
            row("Good to know", "1", &["t3"])
        ]
    );
    nimbra.update(cx, |n, cx| {
        n.put_away_todays(0, false, cx);
        n.put_away_todays(1, false, cx);
    });
    assert_eq!(
        on_the_desktop(&nimbra, cx),
        [row("Good to know", "1", &["t3"])]
    );
    let note = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| (n.today_widget().note, n.today_widget().empty))
    };
    assert_eq!(note(cx).0, "Nobody is waiting on you.");
    nimbra.update(cx, |n, cx| n.put_away_todays(2, false, cx));
    assert!(on_the_desktop(&nimbra, cx).is_empty());
    assert_eq!(note(cx).1, "Nobody is waiting on you.");
    // The day before's is not shown as today's.
    nimbra.update(cx, |n, _| {
        let brief = n.today.brief.as_mut().expect("a brief");
        brief.items[0].gone = None;
        brief.day = brief.day.pred_opt().expect("a day before");
    });
    assert!(on_the_desktop(&nimbra, cx).is_empty());
}

#[cfg(target_os = "macos")]
#[test]
fn a_widgets_line_says_it_in_short_or_by_its_subject() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    prepared(&nimbra, cx);
    nimbra.update(cx, |n, _| {
        let item = &mut n.today.brief.as_mut().expect("a brief").items[1];
        item.short.clear();
        item.subject = "Contract v3".into();
    });
    let content = nimbra.read_with(cx, |n, _| n.today_widget());
    let about: Vec<_> = content.sections[0].lines.iter().map(|l| &l.about).collect();
    assert_eq!(about, ["t1 in short", "Contract v3"]);
}

#[cfg(target_os = "macos")]
#[test]
fn a_widgets_line_opens_its_email_beside_the_page() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    prepared(&nimbra, cx);
    let links: Vec<String> = nimbra.read_with(cx, |n, _| {
        let needs = n.today_widget().sections.remove(0);
        needs.lines.into_iter().map(|line| line.link).collect()
    });
    nimbra.update(cx, |n, cx| {
        for other in ["nimbra://inbox", "nimbra://todays", "https://today.example"] {
            assert!(!n.open_today_link(other, cx), "{other}");
        }
        n.leave_today();
        assert!(n.open_today_link("nimbra://today", cx));
    });
    cx.run_until_parked();
    assert!(nimbra.read_with(cx, |n, _| n.today.covers() && n.today.mail.is_none()));
    nimbra.update(cx, |n, cx| assert!(n.open_today_link(&links[1], cx)));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.today.mail.as_ref().map(|mail| mail.item), Some(1));
    });
}

/// Nimbra opened by the click: the kept brief comes first, or the day would be prepared anew.
#[cfg(target_os = "macos")]
#[test]
fn a_widgets_link_waits_for_the_kept_day() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    nimbra.update(cx, |n, cx| {
        n.leave_today();
        n.today.read = false;
        assert!(n.open_today_link("nimbra://today", cx));
    });
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.today.is_open()));
    prepared(&nimbra, cx);
    nimbra.update(cx, |n, _| n.today.read = true);
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert!(n.today.is_open() && matches!(n.today.state, State::Rest));
    });
}
