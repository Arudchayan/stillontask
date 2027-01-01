//! Nudge copy, card specs, the deferral queue and the show gate.
//!
//! Everything here is pure (no Win32 calls, no engine mutation) so it can be
//! unit-tested without a window station. Card copy comes from the `sot-copy`
//! built-in English pack (levels 0-2, alpha scope).

use std::time::Instant;

use sot_copy::{CopyTrigger, NudgeCopy, RenderContext};
use sot_core::{Config, Effect, MAX_SNOOZES_PER_DAY, Target, Trigger};
use sot_platform_windows::session::NotificationState;
use sot_surface_windows::{CardButton, CardSpec};

/// Button id: "Back to it".
pub const BTN_BACK_TO_IT: &str = "back_to_it";
/// Button id: "5 more minutes".
pub const BTN_FIVE_MORE: &str = "five_more";
/// Button id: "Done for today".
pub const BTN_DONE: &str = "done";

/// How long a nudge card stays up before it auto-dismisses.
pub const CARD_AUTO_DISMISS_MS: u32 = 30_000;
/// How long a compact notification bar stays up before it auto-dismisses.
pub const NOTIFICATION_BAR_AUTO_DISMISS_MS: u32 = 7_000;
/// Longest title or body accepted by [`card_content`].
pub const MAX_CARD_TEXT_CHARS: usize = 160;
/// How long an effect deferred by an unsafe gate stays deliverable.
pub const PENDING_TTL_SECS: u64 = 300;
/// Longest rule label spliced into a template (before the final clamp).
const MAX_LABEL_CHARS: usize = 48;
/// Used only when no `sot-copy` line renders (e.g. future levels 3-4).
const FALLBACK_BODY: &str =
    "Still on task? Take a breath, check where you are, and pick the next step.";

/// Maps an engine trigger to its copy-library trigger.
pub fn copy_trigger(trigger: Trigger) -> CopyTrigger {
    match trigger {
        Trigger::Warning80 => CopyTrigger::Warning80,
        Trigger::FiveMinLeft => CopyTrigger::FiveMinLeft,
        Trigger::LimitReached => CopyTrigger::LimitReached,
        Trigger::ThirdOpenIn10Min => CopyTrigger::ThirdOpenIn10Min,
        Trigger::ReopenAfterLimit => CopyTrigger::ReopenAfterLimit,
        Trigger::NextDayRestart => CopyTrigger::NextDayRestart,
    }
}

/// Values available to copy templates for one nudge. Missing slots (task,
/// opens, time…) make `sot-copy` use the line's fallback, never a partial fill.
fn render_context(label: &str, used_sec: u32, limit_sec: u32) -> RenderContext {
    let used_min = used_sec / 60;
    let limit_min = (limit_sec / 60).max(1);
    let remaining_min = limit_sec.saturating_sub(used_sec) / 60;
    let over_min = used_sec.saturating_sub(limit_sec) / 60;
    RenderContext::new()
        .with_site(label)
        .with_app(label)
        .with_used(format!("{used_min}m"))
        .with_limit(format!("{limit_min}m"))
        .with_remaining(format!("{remaining_min}m"))
        .with_over(format!("{over_min}m"))
        .with_window("10")
        .with_minutes(used_min.to_string())
}

/// Deterministic FNV-1a seed so the same context is reproducible in tests while
/// different rules/usage pick different lines from the pack.
fn render_seed(trigger: Trigger, level: u8, label: &str, used_sec: u32, limit_sec: u32) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let bytes = label
        .bytes()
        .chain(trigger_code(trigger).bytes())
        .chain(std::iter::once(level))
        .chain(used_sec.to_le_bytes())
        .chain(limit_sec.to_le_bytes());
    for byte in bytes {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// Code-only trigger name for diagnostic logs and tests.
pub fn trigger_code(trigger: Trigger) -> &'static str {
    match trigger {
        Trigger::Warning80 => "warning80",
        Trigger::FiveMinLeft => "five_min_left",
        Trigger::LimitReached => "limit_reached",
        Trigger::ThirdOpenIn10Min => "third_open",
        Trigger::ReopenAfterLimit => "reopen_after_limit",
        Trigger::NextDayRestart => "next_day_restart",
    }
}

/// How an engine effect is delivered to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryChannel {
    /// No-activate nudge card with the standard action buttons.
    Card,
    /// Compact no-button notification bar without target names.
    NotificationBar,
}

/// Maps an engine trigger to its delivery channel.
///
/// Pre-limit warnings (`Warning80`, `FiveMinLeft`) are informational and use
/// the compact notification bar channel (no target names, no buttons).
/// Boundary and check-in triggers open the no-activate card.
pub fn delivery_channel(trigger: Trigger) -> DeliveryChannel {
    match trigger {
        Trigger::Warning80 | Trigger::FiveMinLeft => DeliveryChannel::NotificationBar,
        Trigger::LimitReached
        | Trigger::ThirdOpenIn10Min
        | Trigger::ReopenAfterLimit
        | Trigger::NextDayRestart => DeliveryChannel::Card,
    }
}

/// Title and body of one generic (target-free) notification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationContent {
    pub title: String,
    pub body: String,
}

/// Fixed title for every generic warning notification.
pub const GENERIC_NOTIFICATION_TITLE: &str = "StillOnTask";

/// Copies `trigger` to its generic notification content, or `None` for
/// triggers delivered on the card channel.
///
/// The text never contains the rule id, app or site name: a warning must not
/// reveal what the user was doing. The alpha delivers these warnings as a
/// compact, no-button notification bar through [`notification_bar_spec`] on
/// the existing card surface (no WinRT toast registration, no extra
/// dependencies); the tray balloon remains only for status/error notices.
pub fn generic_notification_content(trigger: Trigger) -> Option<NotificationContent> {
    let body = match trigger {
        Trigger::Warning80 => "A limit is almost up.",
        Trigger::FiveMinLeft => "Five minutes left on a limit.",
        _ => return None,
    };
    Some(NotificationContent {
        title: GENERIC_NOTIFICATION_TITLE.to_owned(),
        body: body.to_owned(),
    })
}

/// Builds the compact, no-button notification bar spec for a pre-limit
/// warning trigger, or `None` for triggers delivered on the card channel.
///
/// The bar uses the same no-activate surface as nudge cards with no buttons,
/// a target-free title/body, and a short 7-second auto-dismiss.
pub fn notification_bar_spec(trigger: Trigger) -> Option<CardSpec> {
    let content = generic_notification_content(trigger)?;
    Some(CardSpec {
        title: content.title,
        body: content.body,
        buttons: Vec::new(),
        auto_dismiss_ms: Some(NOTIFICATION_BAR_AUTO_DISMISS_MS),
        accent: None,
    })
}

/// Tone name shown in the card title. Level 0 never emits; it and level 1 are
/// Gentle, level 2 Coach, then Snarky / Savage (post-alpha).
pub fn tone_name(level: u8) -> &'static str {
    match level {
        2 => "Coach",
        3 => "Snarky",
        4 => "Savage",
        _ => "Gentle",
    }
}

/// Title and body of one nudge card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardContent {
    pub title: String,
    pub body: String,
}

/// Clamps `text` to at most `max` characters, ending with `…` when cut.
pub fn clamp_text(text: &str, max: usize) -> String {
    let max = max.max(1);
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let mut out: String = text.chars().take(max - 1).collect();
    out.push('…');
    out
}

/// Renders one card line from the `sot-copy` built-in pack for the trigger,
/// level, label and usage. Never exceeds [`MAX_CARD_TEXT_CHARS`].
pub fn card_content(
    trigger: Trigger,
    level: u8,
    label: &str,
    used_sec: u32,
    limit_sec: u32,
) -> CardContent {
    let raw_label = label.trim();
    let label = if raw_label.is_empty() {
        "this target".to_owned()
    } else {
        clamp_text(raw_label, MAX_LABEL_CHARS)
    };
    let ctx = render_context(&label, used_sec, limit_sec);
    let seed = render_seed(trigger, level, &label, used_sec, limit_sec);
    let body = NudgeCopy::builtin_en()
        .render(level, copy_trigger(trigger), &ctx, seed, &[])
        .map(|rendered| rendered.text)
        .unwrap_or_else(|| FALLBACK_BODY.to_owned());
    CardContent {
        title: clamp_text(
            &format!("StillOnTask · {}", tone_name(level)),
            MAX_CARD_TEXT_CHARS,
        ),
        body: clamp_text(&body, MAX_CARD_TEXT_CHARS),
    }
}

/// Whether a rule with `snoozes_used` snoozes today may still be snoozed.
pub fn snooze_allowed(snoozes_used: u8) -> bool {
    snoozes_used < MAX_SNOOZES_PER_DAY
}

/// Action buttons for a nudge card: Back to it (primary), optionally 5 more
/// minutes, Done for today. "5 more minutes" is omitted once the rule has
/// exhausted its daily snooze allowance so the card never offers a refusal.
pub fn card_buttons(allow_snooze: bool) -> Vec<CardButton> {
    let mut buttons = vec![CardButton {
        id: BTN_BACK_TO_IT.to_owned(),
        label: "Back to it".to_owned(),
        primary: true,
    }];
    if allow_snooze {
        buttons.push(CardButton {
            id: BTN_FIVE_MORE.to_owned(),
            label: "5 more minutes".to_owned(),
            primary: false,
        });
    }
    buttons.push(CardButton {
        id: BTN_DONE.to_owned(),
        label: "Done for today".to_owned(),
        primary: false,
    });
    buttons
}

/// Wraps card content into a surface spec with the standard buttons and timeout.
pub fn card_spec(content: CardContent, allow_snooze: bool) -> CardSpec {
    CardSpec {
        title: content.title,
        body: content.body,
        buttons: card_buttons(allow_snooze),
        auto_dismiss_ms: Some(CARD_AUTO_DISMISS_MS),
        accent: None,
    }
}

/// Human label for a rule's target: app name, site domain, or group name.
pub fn rule_label(config: &Config, rule_id: &str) -> String {
    let Some(rule) = config.rules.iter().find(|rule| rule.id == rule_id) else {
        return "this target".to_owned();
    };
    match &rule.target {
        Target::App { exe } => capitalize(&strip_exe_suffix(exe)),
        Target::Site { domain } => domain.clone(),
        Target::Group { name } => capitalize(name),
    }
}

fn strip_exe_suffix(exe: &str) -> String {
    let trimmed = exe.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() > 4 && bytes[bytes.len() - 4..].eq_ignore_ascii_case(b".exe") {
        trimmed[..trimmed.len() - 4].to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => {
            let mut out: String = first.to_uppercase().collect();
            out.push_str(chars.as_str());
            out
        }
        None => String::new(),
    }
}

/// Sample Gentle card shown by the tray's "Nudge me now" action. It uses the
/// real card surface with a demo target and never touches engine state.
pub fn preview_card_spec() -> CardSpec {
    card_spec(
        card_content(Trigger::LimitReached, 1, "Demo", 30 * 60, 30 * 60),
        true,
    )
}

/// A nudge produced by the engine but not yet shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingEffect {
    /// The effect waiting to be shown.
    pub effect: Effect,
    /// Deadline after which the effect is dropped instead of shown.
    pub expires_at: Instant,
}

/// Defers `effect` for [`PENDING_TTL_SECS`]; a newer effect replaces the old one.
pub fn defer(pending: &mut Option<PendingEffect>, effect: Effect, now: Instant) {
    *pending = Some(PendingEffect {
        effect,
        expires_at: now + std::time::Duration::from_secs(PENDING_TTL_SECS),
    });
}

/// Drops the pending effect once its deadline has passed. Returns true if it
/// was dropped.
pub fn expire_pending(pending: &mut Option<PendingEffect>, now: Instant) -> bool {
    let expired = pending.as_ref().is_some_and(|item| now >= item.expires_at);
    if expired {
        *pending = None;
    }
    expired
}

/// Takes the pending effect, or `None` when it was missing or already expired.
pub fn take_live(pending: &mut Option<PendingEffect>, now: Instant) -> Option<Effect> {
    let item = pending.take()?;
    (now < item.expires_at).then_some(item.effect)
}

/// Inputs to the "may a card be shown right now?" decision.
#[derive(Debug, Clone, Copy)]
pub struct ShowGate {
    pub paused: bool,
    pub locked: bool,
    pub suspended: bool,
    pub session_active: bool,
    /// QUNS notification state; `None` when the query failed (does not veto).
    pub notification_state: Option<NotificationState>,
    pub foreground_fullscreen: bool,
    /// A known conferencing executable is running (windowed call guard).
    pub meeting_active: bool,
    /// One of our own windows (Today/Settings) is focused; stay quiet.
    pub own_window_active: bool,
}

/// A card may be shown only when nothing is suppressing surfaces.
pub fn show_allowed(gate: &ShowGate) -> bool {
    !gate.paused
        && !gate.locked
        && !gate.suspended
        && gate.session_active
        && gate
            .notification_state
            .is_none_or(|state| state.accepts_notifications())
        && !gate.foreground_fullscreen
        && !gate.meeting_active
        && !gate.own_window_active
}

#[cfg(test)]
mod tests {
    use super::*;

    fn effect(rule_id: &str, trigger: Trigger, level: u8) -> Effect {
        Effect {
            rule_id: rule_id.to_owned(),
            trigger,
            level,
        }
    }

    #[test]
    fn card_copy_renders_from_the_builtin_pack() {
        // Same inputs are deterministic and never exceed the card limit.
        let gentle = card_content(Trigger::LimitReached, 1, "Social", 30 * 60, 30 * 60);
        let again = card_content(Trigger::LimitReached, 1, "Social", 30 * 60, 30 * 60);
        assert_eq!(gentle, again);
        assert_eq!(gentle.title, "StillOnTask · Gentle");
        assert!(!gentle.body.is_empty());

        let coach = card_content(Trigger::LimitReached, 2, "Social", 30 * 60, 30 * 60);
        assert_eq!(coach.title, "StillOnTask · Coach");

        // Every alpha trigger and level renders a complete, placeholder-free line.
        let triggers = [
            Trigger::Warning80,
            Trigger::FiveMinLeft,
            Trigger::LimitReached,
            Trigger::ThirdOpenIn10Min,
            Trigger::ReopenAfterLimit,
            Trigger::NextDayRestart,
        ];
        for trigger in triggers {
            for level in 0..=2 {
                let content = card_content(trigger, level, "Social", 24 * 60, 30 * 60);
                assert!(!content.body.is_empty(), "{trigger:?} L{level}");
                assert!(
                    !content.body.contains('{') && !content.body.contains('}'),
                    "unfilled placeholder: {:?}",
                    content.body
                );
                assert!(content.body.chars().count() <= MAX_CARD_TEXT_CHARS);
                assert!(content.title.chars().count() <= MAX_CARD_TEXT_CHARS);
                assert!(!content.body.contains('\n'));
            }
        }

        // Map every engine trigger to the matching copy-library trigger.
        assert_eq!(copy_trigger(Trigger::Warning80), CopyTrigger::Warning80);
        assert_eq!(copy_trigger(Trigger::FiveMinLeft), CopyTrigger::FiveMinLeft);
        assert_eq!(
            copy_trigger(Trigger::LimitReached),
            CopyTrigger::LimitReached
        );
        assert_eq!(
            copy_trigger(Trigger::ThirdOpenIn10Min),
            CopyTrigger::ThirdOpenIn10Min
        );
        assert_eq!(
            copy_trigger(Trigger::ReopenAfterLimit),
            CopyTrigger::ReopenAfterLimit
        );
        assert_eq!(
            copy_trigger(Trigger::NextDayRestart),
            CopyTrigger::NextDayRestart
        );
    }

    #[test]
    fn render_context_carries_formatted_slots() {
        let ctx = render_context("Social", 24 * 60, 30 * 60);
        assert_eq!(ctx.site.as_deref(), Some("Social"));
        assert_eq!(ctx.app.as_deref(), Some("Social"));
        assert_eq!(ctx.used.as_deref(), Some("24m"));
        assert_eq!(ctx.limit.as_deref(), Some("30m"));
        assert_eq!(ctx.remaining.as_deref(), Some("6m"));
        assert_eq!(ctx.over.as_deref(), Some("0m"));
        assert_eq!(ctx.window.as_deref(), Some("10"));
        assert_eq!(ctx.minutes.as_deref(), Some("24"));
        // Missing-by-design slots stay None so the pack uses its fallbacks.
        assert_eq!(ctx.task, None);
        assert_eq!(ctx.opens, None);

        let over = render_context("Social", 39 * 60, 30 * 60);
        assert_eq!(over.remaining.as_deref(), Some("0m"));
        assert_eq!(over.over.as_deref(), Some("9m"));
    }

    #[test]
    fn every_trigger_and_level_fits_the_card_text_limit() {
        let triggers = [
            Trigger::Warning80,
            Trigger::FiveMinLeft,
            Trigger::LimitReached,
            Trigger::ThirdOpenIn10Min,
            Trigger::ReopenAfterLimit,
            Trigger::NextDayRestart,
        ];
        let long_label = "a-very-long-domain-name-that-keeps-going-".repeat(10);
        for trigger in triggers {
            for level in 0..=4 {
                for label in ["Social", long_label.as_str(), "", "   "] {
                    let content = card_content(trigger, level, label, 1440, 1800);
                    assert!(!content.title.is_empty());
                    assert!(!content.body.is_empty());
                    assert!(
                        content.title.chars().count() <= MAX_CARD_TEXT_CHARS,
                        "title too long: {content:?}"
                    );
                    assert!(
                        content.body.chars().count() <= MAX_CARD_TEXT_CHARS,
                        "body too long: {content:?}"
                    );
                    assert!(!content.body.contains('\n'));
                }
            }
        }
        // Levels map to the expected tone names.
        assert_eq!(tone_name(0), "Gentle");
        assert_eq!(tone_name(1), "Gentle");
        assert_eq!(tone_name(2), "Coach");
        assert_eq!(tone_name(3), "Snarky");
        assert_eq!(tone_name(4), "Savage");
        // All six triggers have distinct log codes.
        let mut codes: Vec<&str> = triggers.iter().map(|t| trigger_code(*t)).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), triggers.len());
    }

    #[test]
    fn clamp_text_respects_character_limits() {
        assert_eq!(clamp_text("short", 10), "short");
        assert_eq!(clamp_text("abcdef", 4), "abc…");
        assert_eq!(clamp_text("abcdef", 1), "…");
        assert_eq!(clamp_text("", 0), "");
        assert_eq!(clamp_text("abcdef", 0), "…");
        // Multi-byte characters count as one character each.
        let emoji = "😀".repeat(5);
        let clamped = clamp_text(&emoji, 3);
        assert_eq!(clamped.chars().count(), 3);
        assert!(clamped.ends_with('…'));
    }

    #[test]
    fn preview_card_is_a_gentle_sample_with_the_standard_buttons() {
        let spec = preview_card_spec();
        assert_eq!(spec.title, "StillOnTask · Gentle");
        assert!(!spec.body.is_empty());
        assert!(spec.body.chars().count() <= MAX_CARD_TEXT_CHARS);
        assert_eq!(spec.auto_dismiss_ms, Some(CARD_AUTO_DISMISS_MS));
        assert_eq!(spec.accent, None);
        let ids: Vec<&str> = spec.buttons.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids, [BTN_BACK_TO_IT, BTN_FIVE_MORE, BTN_DONE]);
        let labels: Vec<&str> = spec.buttons.iter().map(|b| b.label.as_str()).collect();
        assert_eq!(labels, ["Back to it", "5 more minutes", "Done for today"]);
        assert!(spec.buttons[0].primary);
        assert!(!spec.buttons[1].primary);
        assert!(!spec.buttons[2].primary);
        assert_eq!(spec.validate(), Ok(()));
    }

    #[test]
    fn snooze_button_is_omitted_when_the_daily_cap_is_reached() {
        assert!(snooze_allowed(0));
        assert!(snooze_allowed(MAX_SNOOZES_PER_DAY - 1));
        assert!(!snooze_allowed(MAX_SNOOZES_PER_DAY));
        assert!(!snooze_allowed(MAX_SNOOZES_PER_DAY + 1));

        let content = card_content(Trigger::LimitReached, 1, "Social", 1800, 1800);
        let allowed = card_spec(content.clone(), true);
        let ids: Vec<&str> = allowed.buttons.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids, [BTN_BACK_TO_IT, BTN_FIVE_MORE, BTN_DONE]);
        assert_eq!(allowed.validate(), Ok(()));

        let capped = card_spec(content, false);
        let ids: Vec<&str> = capped.buttons.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(ids, [BTN_BACK_TO_IT, BTN_DONE]);
        assert_eq!(capped.validate(), Ok(()));

        // Preview always keeps the snooze button.
        let preview = preview_card_spec();
        let preview_ids: Vec<&str> = preview.buttons.iter().map(|b| b.id.as_str()).collect();
        assert_eq!(preview_ids, [BTN_BACK_TO_IT, BTN_FIVE_MORE, BTN_DONE]);
    }

    #[test]
    fn rule_label_comes_from_the_configured_target() {
        let config = Config::from_toml_str(
            r#"
            schema = 1
            [groups.social]
            domains = ["x.com"]
            [[rules]]
            id = "app_rule"
            target = { kind = "app", exe = "discord.exe" }
            daily_limit_sec = 60
            [[rules]]
            id = "site_rule"
            target = { kind = "site", domain = "youtube.com" }
            daily_limit_sec = 60
            [[rules]]
            id = "group_rule"
            target = { kind = "group", name = "social" }
            daily_limit_sec = 60
            "#,
        )
        .expect("config");
        assert_eq!(rule_label(&config, "app_rule"), "Discord");
        assert_eq!(rule_label(&config, "site_rule"), "youtube.com");
        assert_eq!(rule_label(&config, "group_rule"), "Social");
        assert_eq!(rule_label(&config, "missing"), "this target");
        assert_eq!(
            rule_label(
                &Config::from_toml_str(
                    "schema = 1\n[[rules]]\nid = \"tools\"\ntarget = { kind = \"app\", exe = \"My.Tool\" }\ndaily_limit_sec = 60\n"
                )
                .expect("config"),
                "tools"
            ),
            // Config validation normalizes executables to lowercase.
            "My.tool"
        );
        assert_eq!(strip_exe_suffix("discord.exe"), "discord");
        assert_eq!(strip_exe_suffix("discord.EXE"), "discord");
        assert_eq!(strip_exe_suffix(".exe"), ".exe");
        assert_eq!(strip_exe_suffix("My.Tool"), "My.Tool");
    }

    #[test]
    fn pending_keeps_only_the_latest_and_expires_after_five_minutes() {
        let t0 = Instant::now();
        let mut pending = None;
        defer(&mut pending, effect("old", Trigger::Warning80, 1), t0);
        defer(
            &mut pending,
            effect("new", Trigger::LimitReached, 2),
            t0 + std::time::Duration::from_secs(10),
        );
        let item = pending.as_ref().expect("pending");
        assert_eq!(item.effect.rule_id, "new");
        let expires = t0 + std::time::Duration::from_secs(10 + PENDING_TTL_SECS);
        assert_eq!(item.expires_at, expires);

        // Still live just before the deadline, gone exactly at it.
        assert!(!expire_pending(
            &mut pending,
            expires - std::time::Duration::from_millis(1)
        ));
        assert_eq!(
            take_live(&mut pending, expires - std::time::Duration::from_millis(1))
                .expect("still live")
                .rule_id,
            "new"
        );
        assert!(pending.is_none());

        // Expiry drops the item without delivering it.
        defer(&mut pending, effect("late", Trigger::FiveMinLeft, 1), t0);
        assert_eq!(
            take_live(
                &mut pending,
                t0 + std::time::Duration::from_secs(PENDING_TTL_SECS)
            ),
            None
        );
        assert!(pending.is_none());

        defer(&mut pending, effect("stale", Trigger::FiveMinLeft, 1), t0);
        assert!(!expire_pending(
            &mut pending,
            t0 + std::time::Duration::from_secs(299)
        ));
        assert!(pending.is_some());
        assert!(expire_pending(
            &mut pending,
            t0 + std::time::Duration::from_secs(300)
        ));
        assert!(pending.is_none());
        assert!(!expire_pending(
            &mut pending,
            t0 + std::time::Duration::from_secs(301)
        ));
    }

    #[test]
    fn show_gate_blocks_each_suppressor() {
        let open = ShowGate {
            paused: false,
            locked: false,
            suspended: false,
            session_active: true,
            notification_state: Some(NotificationState::AcceptsNotifications),
            foreground_fullscreen: false,
            meeting_active: false,
            own_window_active: false,
        };
        assert!(show_allowed(&open));
        // A failed QUNS query does not veto on its own.
        assert!(show_allowed(&ShowGate {
            notification_state: None,
            ..open
        }));

        for blocked in [
            ShowGate {
                paused: true,
                ..open
            },
            ShowGate {
                locked: true,
                ..open
            },
            ShowGate {
                suspended: true,
                ..open
            },
            ShowGate {
                session_active: false,
                ..open
            },
            ShowGate {
                foreground_fullscreen: true,
                ..open
            },
            ShowGate {
                notification_state: Some(NotificationState::Busy),
                ..open
            },
            ShowGate {
                notification_state: Some(NotificationState::NotPresent),
                ..open
            },
            ShowGate {
                notification_state: Some(NotificationState::QuietTime),
                ..open
            },
            ShowGate {
                notification_state: Some(NotificationState::Unknown(42)),
                ..open
            },
            ShowGate {
                meeting_active: true,
                ..open
            },
            ShowGate {
                own_window_active: true,
                ..open
            },
        ] {
            assert!(!show_allowed(&blocked), "{blocked:?}");
        }
    }

    #[test]
    fn delivery_channel_routes_pre_limit_warnings_to_the_notification_bar() {
        for trigger in [Trigger::Warning80, Trigger::FiveMinLeft] {
            assert_eq!(
                delivery_channel(trigger),
                DeliveryChannel::NotificationBar,
                "{trigger:?}"
            );
        }
        for trigger in [
            Trigger::LimitReached,
            Trigger::ReopenAfterLimit,
            Trigger::ThirdOpenIn10Min,
            Trigger::NextDayRestart,
        ] {
            assert_eq!(
                delivery_channel(trigger),
                DeliveryChannel::Card,
                "{trigger:?}"
            );
        }
    }

    #[test]
    fn generic_notification_copy_is_target_free_and_short() {
        assert_eq!(generic_notification_content(Trigger::LimitReached), None);
        assert_eq!(
            generic_notification_content(Trigger::ReopenAfterLimit),
            None
        );
        assert_eq!(
            generic_notification_content(Trigger::ThirdOpenIn10Min),
            None
        );
        assert_eq!(generic_notification_content(Trigger::NextDayRestart), None);

        let warning = generic_notification_content(Trigger::Warning80).expect("warning content");
        assert_eq!(warning.title, "StillOnTask");
        assert_eq!(warning.body, "A limit is almost up.");
        let five = generic_notification_content(Trigger::FiveMinLeft).expect("five-min content");
        assert_eq!(five.title, "StillOnTask");
        assert_eq!(five.body, "Five minutes left on a limit.");

        // No rule id, app or site identifiers in the generic text.
        let forbidden = [
            "social",
            "video",
            "x.com",
            "twitter",
            "youtube",
            "chrome",
            "discord",
            "rule",
            "social-30",
            "video-45",
        ];
        for trigger in [Trigger::Warning80, Trigger::FiveMinLeft] {
            let content = generic_notification_content(trigger).expect("content");
            let combined = format!("{} {}", content.title, content.body).to_lowercase();
            for needle in forbidden {
                assert!(!combined.contains(needle), "{trigger:?}: {combined}");
            }
            assert!(content.body.chars().count() <= MAX_CARD_TEXT_CHARS);
            assert!(content.title.encode_utf16().count() <= 63);
            assert!(content.body.encode_utf16().count() <= 255);
        }
    }

    #[test]
    fn notification_bar_spec_is_compact_buttonless_and_target_free() {
        for trigger in [Trigger::Warning80, Trigger::FiveMinLeft] {
            let spec = notification_bar_spec(trigger).expect("notification bar");
            let content = generic_notification_content(trigger).expect("content");
            assert_eq!(spec.title, "StillOnTask");
            assert_eq!(spec.body, content.body);
            assert!(spec.buttons.is_empty());
            assert_eq!(spec.auto_dismiss_ms, Some(NOTIFICATION_BAR_AUTO_DISMISS_MS));
            assert_eq!(spec.auto_dismiss_ms, Some(7_000));
            assert_eq!(spec.accent, None);
            assert_eq!(spec.validate(), Ok(()));
        }
        for trigger in [
            Trigger::LimitReached,
            Trigger::ReopenAfterLimit,
            Trigger::ThirdOpenIn10Min,
            Trigger::NextDayRestart,
        ] {
            assert_eq!(notification_bar_spec(trigger), None, "{trigger:?}");
        }
    }

    #[test]
    fn targets_and_titles_stay_well_formed() {
        let content = card_content(Trigger::LimitReached, 2, "  Social  ", 1800, 1800);
        assert!(!content.body.is_empty());
        assert_eq!(content.title, "StillOnTask · Coach");
        let empty = card_content(Trigger::Warning80, 1, "   ", 1440, 1800);
        assert!(!empty.body.is_empty());
        // Long labels are clamped before rendering and the final card text fits.
        let long = "a-very-long-target-label-".repeat(8);
        let clamped = card_content(Trigger::LimitReached, 1, &long, 1800, 1800);
        assert!(clamped.body.chars().count() <= MAX_CARD_TEXT_CHARS);
        assert!(!clamped.body.contains('{'));
        assert_eq!(clamp_text("  ", 10), "  ");
    }
}
