//! The panel on the right of the mail where the user asks about it: their own Claude Code
//! searches and reads the mail with Nimbra's tools and answers (`crate::ai::chat`), with
//! links that open the emails it means.
//!
//! What it may reach is what the user gave assistants in Settings › Assistants MCP; the
//! panel is one of them (`chat::CLIENT`), listed and forgotten there like any other. The
//! panel is a view of its own, so an answer coming in draws the panel alone.

use std::ops::Range;
use std::time::{Duration, Instant};

use gpui::{Role, ScrollHandle, Task, UnderlineStyle, WeakEntity};

use super::*;
use crate::ai::{
    chat::{self, Chat, Said, Step},
    model::AiError,
    settings::{self as ai_settings, Provider},
};
use crate::mcp::access::{self, Level};
use settings_window::settings_ai;

const WIDTH: f32 = 380.;
const STEPS_SHOWN: usize = 4;

/// The panel in the main window: whether it is open, and its slide.
#[derive(Default)]
pub(super) struct Ask {
    panel: Option<Entity<AskPanel>>,
    open: bool,
    toggled: Option<Instant>,
    slides: usize,
}

impl Nimbra {
    /// ⌥⌘J, the reader's sparkles and the command bar: opens the panel with its field ready
    /// to type in, or closes it. What was said stays until New conversation.
    pub(super) fn toggle_ask(&mut self, cx: &mut Context<Self>) {
        if !self.ask.open && !ai_settings::load().ready() {
            return self.open_settings_on(Some(settings_window::Tab::Ai), None, cx);
        }
        self.ask.open = !self.ask.open;
        self.ask.toggled = (!crate::system::reduces_motion()).then(Instant::now);
        self.ask.slides += 1;
        if self.ask.open {
            let t = self.theme();
            let owner = cx.entity();
            let panel = self
                .ask
                .panel
                .get_or_insert_with(|| cx.new(|cx| AskPanel::new(&owner, &t, cx)));
            self.pending_focus = Some(panel.read(cx).prompt.read(cx).focus_handle(cx));
        } else {
            self.pending_focus = Some(self.focus.clone());
        }
        cx.notify();
    }

    /// The width the panel takes from the panes.
    pub(super) fn ask_room(&self) -> f32 {
        if self.ask.open { WIDTH } else { 0. }
    }

    /// The panel's place in the window's row, sliding as the list's does.
    pub(super) fn ask_slot(&self) -> Option<AnyElement> {
        const SLIDE: Duration =
            Duration::from_millis((sidebar::PANEL_SLIDE_SECONDS * 1000.) as u64);
        let panel = self.ask.panel.as_ref()?;
        let moving = self.ask.toggled.is_some_and(|at| at.elapsed() < SLIDE);
        if !self.ask.open && !moving {
            return None;
        }
        let slot = div().flex_none().h_full().overflow_hidden().child(
            div().w(dp(WIDTH)).h_full().child(
                panel
                    .clone()
                    .cached(gpui::StyleRefinement::default().size_full()),
            ),
        );
        if !moving {
            return Some(slot.w(dp(WIDTH)).into_any_element());
        }
        let (from, to) = if self.ask.open { (0., 1.) } else { (1., 0.) };
        Some(
            slot.with_animation(
                ("ask-width", self.ask.slides),
                Animation::new(SLIDE).with_easing(sidebar::panel_ease),
                move |slot, delta| slot.w(dp(WIDTH * (from + (to - from) * delta))),
            )
            .into_any_element(),
        )
    }

    /// The reader toolbar's way in, once writing help is set up.
    pub(super) fn ask_button(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        ai_settings::load().ready().then(|| {
            icon_button(t, "sparkles")
                .id("ask")
                .accessibility_id("reader-ask")
                .press(t)
                .role(Role::Button)
                .aria_expanded(self.ask.open)
                .labelled_tip(
                    t.dark,
                    t!("shortcuts-action-ai-ask"),
                    crate::shortcuts::label("ai-ask"),
                )
                .when(self.ask.open, |d| d.bg(t.selected))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_ask(cx)))
                .into_any_element()
        })
    }
}

/// What still has to be done before the first question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Missing {
    /// The panel speaks with Claude Code only.
    ClaudeCode,
    /// No account allows assistants anything.
    Accounts,
    /// The user hasn't said yes to the panel reading their mail.
    Consent,
}

fn missing() -> Option<Missing> {
    let settings = ai_settings::load();
    if settings.provider != Provider::ClaudeCode || !settings.ready() {
        return Some(Missing::ClaudeCode);
    }
    let access = access::turned_on().then(access::loaded).flatten();
    match access {
        Some(access) if access.highest() > Level::Off => {
            (access.allowed(chat::CLIENT) != Some(true)).then_some(Missing::Consent)
        }
        _ => Some(Missing::Accounts),
    }
}

#[derive(Debug, PartialEq)]
enum TurnState {
    Answering,
    Stopping,
    Done,
    Stopped,
    Failed(AiError),
}

/// A question and its answer.
struct Turn {
    question: SharedString,
    steps: Vec<Step>,
    unfolded: bool,
    answer: String,
    state: TurnState,
}

impl Turn {
    fn new(question: String) -> Self {
        Self {
            question: question.into(),
            steps: Vec::new(),
            unfolded: false,
            answer: String::new(),
            state: TurnState::Answering,
        }
    }

    fn answering(&self) -> bool {
        matches!(self.state, TurnState::Answering | TurnState::Stopping)
    }

    fn hear(&mut self, said: Said) {
        if !self.answering() {
            return;
        }
        match said {
            Said::Text(text) => self.answer.push_str(&text),
            Said::Step(step) => {
                self.answer.clear();
                if self.steps.last() != Some(&step) {
                    self.steps.push(step);
                }
            }
            Said::Answered => self.state = TurnState::Done,
            Said::Stopped if self.state == TurnState::Stopping => self.state = TurnState::Stopped,
            Said::Stopped => self.state = TurnState::Failed(AiError::Provider),
            Said::Failed(why) | Said::Ended(why) => self.state = TurnState::Failed(why),
        }
    }

    /// Whether the last thing done to a draft was writing it, not sending or deleting it.
    fn left_a_draft(&self) -> bool {
        self.steps
            .iter()
            .rev()
            .find(|step| step.tool.ends_with("_draft"))
            .is_some_and(|step| matches!(step.tool.as_str(), "create_draft" | "update_draft"))
    }
}

pub(super) struct AskPanel {
    nimbra: WeakEntity<Nimbra>,
    prompt: Entity<TextInput>,
    turns: Vec<Turn>,
    chat: Option<Chat>,
    hearing: Option<Task<()>>,
    scroll: ScrollHandle,
    missing: Option<Missing>,
    copied: Option<usize>,
    _watch: gpui::Subscription,
    _typing: gpui::Subscription,
}

impl AskPanel {
    fn new(nimbra: &Entity<Nimbra>, t: &Theme, cx: &mut Context<Self>) -> Self {
        let prompt = cx.new(|cx| {
            let mut input = TextInput::new(cx, &t!("ask-placeholder"), t.faint, t.violet);
            input.tab_moves_focus();
            input
        });
        let typing = cx.subscribe(&prompt, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Enter) {
                this.ask_typed(cx);
            }
        });
        let watch = cx.observe(nimbra, |this, _, cx| {
            this.missing = missing();
            cx.notify();
        });
        Self {
            nimbra: nimbra.downgrade(),
            prompt,
            turns: Vec::new(),
            chat: None,
            hearing: None,
            scroll: ScrollHandle::new(),
            missing: missing(),
            copied: None,
            _watch: watch,
            _typing: typing,
        }
    }

    fn answering(&self) -> bool {
        self.turns.last().is_some_and(Turn::answering)
    }

    fn ask_typed(&mut self, cx: &mut Context<Self>) {
        let question = self.prompt.read(cx).text().trim().to_string();
        if question.is_empty() || self.answering() || self.missing.is_some() {
            return;
        }
        self.prompt
            .update(cx, |prompt, cx| prompt.set(String::new(), 0, cx));
        self.ask(question, cx);
    }

    fn ask(&mut self, question: String, cx: &mut Context<Self>) {
        if self.answering() || self.missing.is_some() {
            return;
        }
        let mut turn = Turn::new(question.clone());
        match &self.chat {
            Some(chat) => chat.ask(&question),
            None => match Chat::start(&ai_settings::load(), &question) {
                Ok((chat, said)) => {
                    self.chat = Some(chat);
                    self.hearing = Some(Self::listen(said, cx));
                }
                Err(why) => turn.state = TurnState::Failed(why),
            },
        }
        self.turns.push(turn);
        self.scroll.scroll_to_bottom();
        cx.notify();
    }

    fn listen(
        mut said: futures::channel::mpsc::UnboundedReceiver<Said>,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        cx.spawn(async move |this, cx| {
            use futures::StreamExt as _;
            while let Some(said) = said.next().await {
                if this.update(cx, |this, cx| this.hear(said, cx)).is_err() {
                    break;
                }
            }
        })
    }

    fn hear(&mut self, said: Said, cx: &mut Context<Self>) {
        let at_bottom = self.at_bottom();
        if matches!(said, Said::Ended(_)) {
            self.chat = None;
        }
        if let Some(turn) = self.turns.last_mut() {
            turn.hear(said);
        }
        if at_bottom {
            self.scroll.scroll_to_bottom();
        }
        cx.notify();
    }

    fn at_bottom(&self) -> bool {
        from_screen(self.scroll.max_offset().y + self.scroll.offset().y) < 24.
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        if let (Some(chat), Some(turn)) = (&self.chat, self.turns.last_mut())
            && turn.state == TurnState::Answering
        {
            chat.stop();
            turn.state = TurnState::Stopping;
            cx.notify();
        }
    }

    /// Forgets what was said: the program that held it ends.
    fn start_over(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.hearing = None;
        self.chat = None;
        self.turns.clear();
        window.focus(&self.prompt.read(cx).focus_handle(cx), cx);
        cx.notify();
    }

    fn allow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.prompt.read(cx).focus_handle(cx), cx);
        let recorded = cx.background_spawn(async {
            access::change(|access| {
                access.clients.retain(|client| client.name != chat::CLIENT);
                access.clients.push(access::Client {
                    name: chat::CLIENT.into(),
                    allowed: true,
                    answered_ms: access::now_ms(),
                    seen_ms: 0,
                });
            })
        });
        cx.spawn(async move |this, cx| {
            if let Err(error) = recorded.await {
                eprintln!("nimbra: assistants: {error:#}");
            }
            this.update(cx, |this, cx| {
                this.missing = missing();
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.nimbra
            .update(cx, |nimbra, cx| nimbra.toggle_ask(cx))
            .ok();
    }

    fn open_settings(&mut self, tab: settings_window::Tab, cx: &mut Context<Self>) {
        self.nimbra
            .update(cx, |nimbra, cx| {
                nimbra.open_settings_on(Some(tab), None, cx)
            })
            .ok();
    }

    fn copy(&mut self, turn: usize, cx: &mut Context<Self>) {
        let Some(answer) = self.turns.get(turn).map(|turn| &turn.answer) else {
            return;
        };
        let text = answer
            .lines()
            .map(|line| inline(line).text)
            .collect::<Vec<_>>()
            .join("\n");
        cx.write_to_clipboard(gpui::ClipboardItem::new_string(text));
        self.copied = Some(turn);
        cx.notify();
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(2)).await;
            this.update(cx, |this, cx| {
                this.copied = None;
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn header(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let settings = ai_settings::load();
        reading::toolbar(t)
            .pl(dp(16.))
            .gap(dp(8.))
            .child(icon("sparkles", 16., t.mint))
            .child(
                div()
                    .id("ask-title")
                    .role(Role::Heading)
                    .aria_level(2)
                    .aria_label(t!("ask-title"))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(t!("ask-title")),
            )
            .child(
                meta(SharedString::from(ai_ui::source(&settings)), t.text3)
                    .flex_1()
                    .min_w(dp(0.))
                    .truncate(),
            )
            .when(!self.turns.is_empty(), |d| {
                d.child(
                    icon_button(t, "plus")
                        .id("ask-new")
                        .press(t)
                        .role(Role::Button)
                        .labelled_tip(t.dark, t!("ask-new"), "")
                        .on_click(cx.listener(|this, _, window, cx| this.start_over(window, cx))),
                )
            })
            .child(
                icon_button(t, "x")
                    .id("ask-close")
                    .press(t)
                    .role(Role::Button)
                    .labelled_tip(
                        t.dark,
                        t!("ai-card-close"),
                        crate::shortcuts::label("ai-ask"),
                    )
                    .on_click(cx.listener(|this, _, _, cx| this.close(cx))),
            )
            .into_any_element()
    }

    /// Before the first question: what it is for, and a few to start from.
    fn suggestions(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let email_open = self
            .nimbra
            .read_with(cx, |nimbra, cx| nimbra.on_screen(cx).open.is_some())
            .unwrap_or(false);
        let mut asks = Vec::new();
        if email_open {
            asks.push(("ask-suggest-todo", "circle-check"));
            asks.push(("ask-suggest-reply", "reply"));
        }
        asks.push(("ask-suggest-waiting", "clock"));
        asks.push(("ask-suggest-week", "inbox"));
        let hover = t.hover;
        div()
            .flex()
            .flex_col()
            .gap(dp(16.))
            .child(
                div()
                    .id("ask-hint")
                    .role(Role::Paragraph)
                    .aria_label(t!("ask-hint"))
                    .text_size(dp(14.))
                    .line_height(dp(21.))
                    .text_color(t.text2)
                    .child(t!("ask-hint")),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(dp(6.))
                    .children(asks.into_iter().map(|(key, glyph)| {
                        let words = crate::i18n::lookup(key, None);
                        div()
                            .id(key)
                            .a11y_button(words.clone())
                            .flex()
                            .items_center()
                            .gap(dp(10.))
                            .px(dp(12.))
                            .py(dp(9.))
                            .rounded(dp(10.))
                            .border_1()
                            .border_color(t.border)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover))
                            .press_soft()
                            .child(icon(glyph, 14., t.text3))
                            .child(div().flex_1().min_w(dp(0.)).child(words.clone()))
                            .on_click(
                                cx.listener(move |this, _, _, cx| this.ask(words.to_string(), cx)),
                            )
                    })),
            )
            .into_any_element()
    }

    fn set_up(&self, t: &Theme, missing: Missing, cx: &mut Context<Self>) -> AnyElement {
        let settings_button = |tab: settings_window::Tab, cx: &mut Context<Self>| {
            button(t, ButtonKind::Primary, &t!("ai-card-open-settings"), None)
                .id("ask-settings")
                .a11y_button(t!("ai-card-open-settings"))
                .press_soft()
                .on_click(cx.listener(move |this, _, _, cx| this.open_settings(tab, cx)))
        };
        let (words, answers) = match missing {
            Missing::ClaudeCode => (
                t!("ask-needs-claude-code"),
                vec![settings_button(settings_window::Tab::Ai, cx)],
            ),
            Missing::Accounts => (
                t!("ask-needs-accounts"),
                vec![settings_button(settings_window::Tab::Assistants, cx)],
            ),
            Missing::Consent => (
                t!("ask-notice"),
                vec![
                    button(t, ButtonKind::Primary, &t!("ai-card-continue"), None)
                        .id("ask-continue")
                        .a11y_button(t!("ai-card-continue"))
                        .press_soft()
                        .on_click(cx.listener(|this, _, window, cx| this.allow(window, cx))),
                    button(t, ButtonKind::Ghost, &t!("ai-card-cancel"), None)
                        .id("ask-cancel")
                        .a11y_button(t!("ai-card-cancel"))
                        .press_soft()
                        .on_click(cx.listener(|this, _, _, cx| this.close(cx))),
                ],
            ),
        };
        ai_ui::consent(t, "ask-consent", words, answers).into_any_element()
    }

    fn turn(&self, t: &Theme, at: usize, turn: &Turn, cx: &mut Context<Self>) -> AnyElement {
        let question = div()
            .id(("ask-question", at))
            .role(Role::Label)
            .aria_label(turn.question.clone())
            .flex()
            .justify_end()
            .child(
                div()
                    .max_w(dp(300.))
                    .px(dp(12.))
                    .py(dp(8.))
                    .rounded(dp(12.))
                    .bg(t.hover)
                    .border_1()
                    .border_color(t.border)
                    .text_size(dp(14.))
                    .line_height(dp(20.))
                    .child(turn.question.clone()),
            );
        let waiting = turn.answering() && turn.answer.trim().is_empty();
        let state = match &turn.state {
            TurnState::Failed(why) => {
                let words = settings_ai::error_text(*why);
                Some(
                    div()
                        .id(("ask-error", at))
                        .role(Role::Alert)
                        .aria_live(gpui::Live::Assertive)
                        .aria_label(words.clone())
                        .child(crate::ui::error_callout(t, &words, None))
                        .into_any_element(),
                )
            }
            TurnState::Stopped => Some(meta(t!("ask-stopped"), t.text3).into_any_element()),
            _ if waiting => Some(
                crate::ui::ai_working(
                    t,
                    meta(t!("ai-card-thinking"), t.text3)
                        .id(("ask-thinking", at))
                        .role(Role::Status)
                        .aria_live(gpui::Live::Polite)
                        .aria_label(t!("ai-card-thinking")),
                )
                .into_any_element(),
            ),
            _ => None,
        };
        div()
            .flex()
            .flex_col()
            .gap(dp(12.))
            .child(question)
            .children(self.steps(t, at, turn, waiting, cx))
            .when(!turn.answer.trim().is_empty(), |d| {
                d.child(self.answer(t, at, turn))
            })
            .children(state)
            .when(turn.state == TurnState::Done, |d| {
                d.child(self.after(t, at, turn, cx))
            })
            .into_any_element()
    }

    /// What it looked at and changed: as it goes while it works, then folded to a line.
    fn steps(
        &self,
        t: &Theme,
        at: usize,
        turn: &Turn,
        waiting: bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if turn.steps.is_empty() {
            return None;
        }
        let line = |step: &Step| {
            let (glyph, words) = describe(step);
            div()
                .flex()
                .items_center()
                .gap(dp(8.))
                .child(icon(glyph, 13., t.text3))
                .child(meta(words, t.text3).flex_1().min_w(dp(0.)).truncate())
        };
        let count = turn.steps.len();
        let list = |steps: &[Step]| {
            div()
                .flex()
                .flex_col()
                .gap(dp(6.))
                .children(steps.iter().map(line))
        };
        if waiting {
            return Some(list(&turn.steps[count.saturating_sub(STEPS_SHOWN)..]).into_any_element());
        }
        let summary = t!("ask-steps", count = count as i64);
        let hover = t.hover;
        Some(
            div()
                .flex()
                .flex_col()
                .gap(dp(8.))
                .child(
                    div().flex().child(
                        div()
                            .id(("ask-steps", at))
                            .a11y_button(summary.clone())
                            .aria_expanded(turn.unfolded)
                            .flex()
                            .items_center()
                            .gap(dp(6.))
                            .ml(dp(-6.))
                            .px(dp(6.))
                            .py(dp(2.))
                            .rounded(dp(6.))
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover))
                            .child(meta(summary, t.text3))
                            .child(icon(
                                if turn.unfolded { "up" } else { "down" },
                                12.,
                                t.text3,
                            ))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if let Some(turn) = this.turns.get_mut(at) {
                                    turn.unfolded = !turn.unfolded;
                                    cx.notify();
                                }
                            })),
                    ),
                )
                .when(turn.unfolded, |d| d.child(list(&turn.steps)))
                .into_any_element(),
        )
    }

    fn answer(&self, t: &Theme, at: usize, turn: &Turn) -> AnyElement {
        let nimbra = self.nimbra.clone();
        let words = |n: usize, text: &str| {
            let Inline { text, runs } = inline(text);
            let highlights: Vec<(Range<usize>, HighlightStyle)> = runs
                .iter()
                .map(|(range, run)| {
                    let mut style = HighlightStyle::default();
                    if run.bold {
                        style.font_weight = Some(FontWeight::SEMIBOLD);
                    }
                    if run.link.is_some() {
                        style.color = Some(t.violet);
                        style.underline = Some(UnderlineStyle {
                            thickness: px(1.),
                            color: Some(t.violet.opacity(0.4)),
                            wavy: false,
                        });
                    }
                    (range.clone(), style)
                })
                .collect();
            let (ranges, links): (Vec<_>, Vec<_>) = runs
                .into_iter()
                .filter_map(|(range, run)| Some((range, run.link?)))
                .unzip();
            let nimbra = nimbra.clone();
            let said = SharedString::from(text.clone());
            let id = at * 1000 + n;
            div()
                .id(("ask-text", id))
                .role(Role::Paragraph)
                .aria_label(said)
                .min_w(dp(0.))
                .child(
                    gpui::InteractiveText::new(
                        ("ask-words", id),
                        StyledText::new(text).with_highlights(highlights),
                    )
                    .on_click(ranges, move |index, _, cx| {
                        nimbra
                            .update(cx, |nimbra, cx| {
                                nimbra.open_message_link_here(&links[index], cx)
                            })
                            .ok();
                    }),
                )
        };
        div()
            .flex()
            .flex_col()
            .gap(dp(8.))
            .text_size(dp(14.))
            .line_height(dp(21.))
            .text_color(t.text)
            .children(
                blocks(&turn.answer)
                    .into_iter()
                    .enumerate()
                    .map(|(n, block)| match block {
                        Block::Paragraph(text) => words(n, &text).into_any_element(),
                        Block::Item { marker, text } => div()
                            .flex()
                            .gap(dp(8.))
                            .child(
                                div()
                                    .flex_none()
                                    .min_w(dp(12.))
                                    .text_color(t.text3)
                                    .child(marker),
                            )
                            .child(words(n, &text).flex_1())
                            .into_any_element(),
                    }),
            )
            .into_any_element()
    }

    /// Under a finished answer: Open Drafts when it wrote one, and Copy.
    fn after(&self, t: &Theme, at: usize, turn: &Turn, cx: &mut Context<Self>) -> AnyElement {
        let copied = self.copied == Some(at);
        div()
            .flex()
            .items_center()
            .gap(dp(6.))
            .when(turn.left_a_draft(), |d| {
                d.child(
                    button(t, ButtonKind::Secondary, &t!("ask-open-drafts"), None)
                        .id(("ask-open-drafts", at))
                        .a11y_button(t!("ask-open-drafts"))
                        .press_soft()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.nimbra
                                .update(cx, |nimbra, cx| nimbra.select_mailbox(View::Drafts, cx))
                                .ok();
                        })),
                )
            })
            .child(
                icon_button(t, if copied { "done" } else { "copy" })
                    .id(("ask-copy", at))
                    .size(dp(26.))
                    .ml(dp(-6.))
                    .press(t)
                    .role(Role::Button)
                    .labelled_tip(
                        t.dark,
                        if copied {
                            t!("reading-copied")
                        } else {
                            t!("ai-card-copy")
                        },
                        "",
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.copy(at, cx))),
            )
            .into_any_element()
    }

    fn field(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let answering = self.answering();
        let go = if answering {
            icon_button(t, "square")
                .id("ask-stop")
                .role(Role::Button)
                .labelled_tip(t.dark, t!("settings-signature-ai-stop"), "esc")
                .press(t)
                .on_click(cx.listener(|this, _, _, cx| this.stop(cx)))
        } else {
            icon_button(t, "send")
                .id("ask-send")
                .role(Role::Button)
                .labelled_tip(t.dark, t!("ask-send"), "↵")
                .press(t)
                .on_click(cx.listener(|this, _, _, cx| this.ask_typed(cx)))
        };
        div()
            .flex_none()
            .px(dp(14.))
            .pb(dp(14.))
            .pt(dp(6.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(dp(8.))
                    .h(dp(42.))
                    .pl(dp(12.))
                    .pr(dp(6.))
                    .rounded(dp(10.))
                    .bg(t.hover)
                    .border_1()
                    .border_color(t.border)
                    .text_size(dp(14.))
                    .child(div().flex_1().min_w(dp(0.)).child(self.prompt.clone()))
                    .child(go),
            )
            .into_any_element()
    }
}

impl Render for AskPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Ok(t) = self.nimbra.read_with(cx, |nimbra, _| nimbra.theme()) else {
            return div().into_any_element();
        };
        let body = match self.missing {
            Some(missing) => vec![self.set_up(&t, missing, cx)],
            None if self.turns.is_empty() => vec![self.suggestions(&t, cx)],
            None => (0..self.turns.len())
                .map(|at| self.turn(&t, at, &self.turns[at], cx))
                .collect(),
        };
        div()
            .id("ask")
            .role(Role::Complementary)
            .aria_label(t!("ask-title"))
            .size_full()
            .flex()
            .flex_col()
            .bg(t.surface)
            .border_l_1()
            .border_color(t.border)
            .on_action(cx.listener(|this, _: &Dismiss, window, cx| {
                if this.answering() {
                    return this.stop(cx);
                }
                this.nimbra
                    .read_with(cx, |nimbra, _| nimbra.focus.clone())
                    .map(|focus| window.focus(&focus, cx))
                    .ok();
            }))
            .child(self.header(&t, cx))
            .child(
                div()
                    .id("ask-turns")
                    .flex_1()
                    .min_h(dp(0.))
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .flex()
                    .flex_col()
                    .gap(dp(24.))
                    .p(dp(16.))
                    .children(body),
            )
            // Before the first yes too: what is typed waits here instead of reaching the
            // mail's one-letter shortcuts.
            .child(self.field(&t, cx))
            .into_any_element()
    }
}

/// A step's icon and words.
fn describe(step: &Step) -> (&'static str, SharedString) {
    let about = step.about.clone();
    match (step.tool.as_str(), about) {
        ("search_threads", Some(query)) => ("search", t!("ask-step-searched", query = query)),
        ("search_threads" | "list_threads", None) => ("list", t!("ask-step-listed")),
        ("list_threads", Some(_)) => ("list", t!("ask-step-listed")),
        ("list_accounts" | "list_mailboxes", _) => ("inbox", t!("ask-step-accounts")),
        ("get_open", _) => ("eye", t!("ask-step-open")),
        ("read_thread" | "read_link", Some(subject)) => {
            ("mail-open", t!("ask-step-read", subject = subject))
        }
        ("read_thread" | "read_link", None) => ("mail-open", t!("ask-step-read-one")),
        ("list_attachments" | "get_attachment", _) => ("attach", t!("ask-step-attachment")),
        ("change_threads" | "change_messages" | "label_threads", Some(subject)) => {
            ("folder", t!("ask-step-changed", subject = subject))
        }
        ("change_threads" | "change_messages" | "label_threads", None) => {
            ("folder", t!("ask-step-changed-some"))
        }
        ("create_draft" | "update_draft", _) => ("draft", t!("ask-step-draft")),
        ("delete_draft", _) => ("trash", t!("ask-step-draft-deleted")),
        ("send_draft", _) => ("send", t!("ask-step-send")),
        _ => ("mail", t!("ask-step-listed")),
    }
}

#[derive(Debug, PartialEq)]
enum Block {
    Paragraph(String),
    Item { marker: String, text: String },
}

/// The answer's paragraphs and list items. Of Markdown, only what the model is asked to use;
/// a heading becomes a bold line.
fn blocks(answer: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut paragraph: Vec<&str> = Vec::new();
    let end = |paragraph: &mut Vec<&str>, blocks: &mut Vec<Block>| {
        if !paragraph.is_empty() {
            blocks.push(Block::Paragraph(paragraph.join("\n")));
            paragraph.clear();
        }
    };
    for line in answer.lines().map(str::trim) {
        let item = ["- ", "* ", "• "]
            .iter()
            .find_map(|marker| line.strip_prefix(marker))
            .map(|text| ("•".to_string(), text))
            .or_else(|| {
                let (number, text) = line.split_once(". ")?;
                let numbered = !number.is_empty()
                    && number.len() <= 2
                    && number.bytes().all(|b| b.is_ascii_digit());
                numbered.then(|| (format!("{number}."), text))
            });
        if let Some((marker, text)) = item {
            end(&mut paragraph, &mut blocks);
            blocks.push(Block::Item {
                marker,
                text: text.trim().to_string(),
            });
        } else if line.is_empty() {
            end(&mut paragraph, &mut blocks);
        } else if line.starts_with('#') {
            end(&mut paragraph, &mut blocks);
            let heading = line.trim_start_matches('#').trim();
            blocks.push(Block::Paragraph(format!("**{heading}**")));
        } else {
            paragraph.push(line);
        }
    }
    end(&mut paragraph, &mut blocks);
    blocks
}

#[derive(Clone, Debug, Default, PartialEq)]
struct Run {
    bold: bool,
    link: Option<String>,
}

#[derive(Debug, Default, PartialEq)]
struct Inline {
    text: String,
    runs: Vec<(Range<usize>, Run)>,
}

impl Inline {
    fn push(&mut self, text: &str, run: &Run) {
        if text.is_empty() {
            return;
        }
        let from = self.text.len();
        self.text.push_str(text);
        if *run == Run::default() {
            return;
        }
        let to = self.text.len();
        match self.runs.last_mut() {
            Some((range, last)) if range.end == from && last == run => range.end = to,
            _ => self.runs.push((from..to, run.clone())),
        }
    }
}

/// A line's bold words and links. Only links to the user's own emails open; any other keeps
/// its words, so an email can't have the model hand the user a link of its sender's.
fn inline(line: &str) -> Inline {
    let mut out = Inline::default();
    let mut bold = false;
    let mut rest = line;
    while let Some(next) = rest.chars().next() {
        if let Some(after) = rest.strip_prefix("**") {
            bold = !bold;
            rest = after;
        } else if let Some((label, target, after)) = link(rest) {
            let run = Run {
                bold,
                link: target
                    .filter(|target| target.starts_with("nimbra://message/"))
                    .map(str::to_string),
            };
            out.push(&label.replace("**", ""), &run);
            rest = after;
        } else {
            let (one, after) = rest.split_at(next.len_utf8());
            out.push(one, &Run { bold, link: None });
            rest = after;
        }
    }
    out
}

/// The Markdown link `text` starts with: its words, where it goes, and what follows. While
/// it is still being written, its words so far and nowhere to go.
fn link(text: &str) -> Option<(&str, Option<&str>, &str)> {
    if !text.starts_with('[') {
        return None;
    }
    let mut depth = 0usize;
    let close = text.char_indices().find_map(|(at, c)| {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            _ => {}
        }
        (depth == 0).then_some(at)
    })?;
    let label = &text[1..close];
    let target = text[close + 1..].strip_prefix('(')?;
    match target.split_once(')') {
        Some((target, after)) => Some((label, Some(target), after)),
        None => Some((label, None, "")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link_run(to: &str) -> Run {
        Run {
            bold: false,
            link: Some(to.into()),
        }
    }

    #[test]
    fn a_link_to_an_email_opens_and_any_other_is_words() {
        let mail = "nimbra://message/%3Ca%40x.test%3E";
        assert_eq!(
            inline(&format!("See [Invoice 42]({mail}).")),
            Inline {
                text: "See Invoice 42.".into(),
                runs: vec![(4..14, link_run(mail))],
            }
        );
        assert_eq!(
            inline("See [your bank](https://evil.test/login)."),
            Inline {
                text: "See your bank.".into(),
                runs: vec![],
            }
        );
    }

    #[test]
    fn a_subject_with_brackets_is_one_link() {
        let mail = "nimbra://message/a";
        let line = inline(&format!("[note] [[nimbra] Build failed]({mail})"));
        assert_eq!(line.text, "[note] [nimbra] Build failed");
        assert_eq!(line.runs, vec![(7..28, link_run(mail))]);
    }

    #[test]
    fn a_link_still_being_written_shows_its_words_only() {
        assert_eq!(inline("See [Invoice](nimbra://mess").text, "See Invoice");
        assert_eq!(inline("See [Inv").text, "See [Inv");
    }

    #[test]
    fn bold_covers_what_is_between_its_stars() {
        let line = inline("Pay **by Friday** at é");
        assert_eq!(line.text, "Pay by Friday at é");
        assert_eq!(
            line.runs,
            vec![(
                4..13,
                Run {
                    bold: true,
                    link: None
                }
            )]
        );
    }

    #[test]
    fn an_answer_is_paragraphs_and_items() {
        let item = |marker: &str, text: &str| Block::Item {
            marker: marker.into(),
            text: text.into(),
        };
        assert_eq!(
            blocks("## Two things\n\nFirst:\n- one\n- two\n\n1. then\n\nIn 2026. Done"),
            vec![
                Block::Paragraph("**Two things**".into()),
                Block::Paragraph("First:".into()),
                item("•", "one"),
                item("•", "two"),
                item("1.", "then"),
                Block::Paragraph("In 2026. Done".into()),
            ]
        );
    }

    #[test]
    fn words_before_a_tool_are_not_the_answer() {
        let mut turn = Turn::new("q".into());
        let step = Step {
            tool: "search_threads".into(),
            about: Some("invoice".into()),
        };
        turn.hear(Said::Text("Let me look.".into()));
        turn.hear(Said::Step(step.clone()));
        turn.hear(Said::Step(step));
        turn.hear(Said::Text("Found it.".into()));
        turn.hear(Said::Answered);
        turn.hear(Said::Text("late".into()));
        assert_eq!(turn.answer, "Found it.");
        assert_eq!(turn.steps.len(), 1);
        assert_eq!(turn.state, TurnState::Done);
    }

    #[test]
    fn drafts_are_offered_only_while_one_is_left_there() {
        let mut turn = Turn::new("q".into());
        let step = |tool: &str| {
            Said::Step(Step {
                tool: tool.into(),
                about: None,
            })
        };
        turn.hear(step("search_threads"));
        assert!(!turn.left_a_draft());
        turn.hear(step("create_draft"));
        turn.hear(step("read_thread"));
        assert!(turn.left_a_draft());
        turn.hear(step("send_draft"));
        assert!(!turn.left_a_draft());
    }
}
