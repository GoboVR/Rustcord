//! Keyword alerts and quiet hours: the types `config::Settings` keeps, and the rules that need
//! no app. Which messages match and the inbox list need the live state and stay in the desktop
//! app's `src/alerts.rs`, which re-exports these.

use crate::model::Id;
use chrono::{DateTime, Datelike, Days, Local, NaiveDate, TimeDelta, TimeZone, Timelike};
use serde::{Deserialize, Serialize};

pub const MAX_KEYWORDS: usize = 50;
pub const MAX_KEYWORD_CHARS: usize = 100;
pub const MAX_PLACES: usize = 100;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Keyword {
    /// Trimmed, lowercase.
    pub text: String,
    pub whole_word: bool,
}

impl Default for Keyword {
    fn default() -> Self {
        Self { text: String::new(), whole_word: true }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct KeywordAlerts {
    pub keywords: Vec<Keyword>,
    /// true: every server; false: only `places`.
    pub everywhere: bool,
    /// Server or channel ids (a channel covers its threads), used while !everywhere.
    pub places: Vec<Id>,
}

impl Default for KeywordAlerts {
    fn default() -> Self {
        Self { keywords: Vec::new(), everywhere: true, places: Vec::new() }
    }
}

impl KeywordAlerts {
    /// Trims and lowercases, drops empties and duplicates (hand-edited files).
    pub fn normalize(&mut self) {
        normalize_words(&mut self.keywords);
        self.places.truncate(MAX_PLACES);
    }

    /// Adds `text` (trimmed, lowercased, whole word). Err is the inline error copy.
    pub fn add(&mut self, text: &str) -> Result<(), &'static str> {
        add_word(&mut self.keywords, text)
    }

    /// In scope: everywhere, or one of the places is the server, the channel or the thread's parent.
    pub fn covers(&self, guild: Id, channel: Id, parent: Option<Id>) -> bool {
        self.everywhere || self.places.iter().any(|&p| p == guild || p == channel || Some(p) == parent)
    }

    /// The first keyword in `text`.
    pub fn find(&self, text: &str) -> Option<&Keyword> {
        find_word(&self.keywords, text)
    }
}

/// Trims and lowercases, drops empties and duplicates, caps the list (hand-edited files).
pub fn normalize_words(list: &mut Vec<Keyword>) {
    let mut seen = std::collections::HashSet::new();
    for k in list.iter_mut() {
        k.text = k.text.trim().to_lowercase();
    }
    list.retain(|k| !k.text.is_empty() && seen.insert(k.text.clone()));
    list.truncate(MAX_KEYWORDS);
}

/// Adds `text` (trimmed, lowercased, whole word) to a word list. Err is the inline error copy.
pub fn add_word(list: &mut Vec<Keyword>, text: &str) -> Result<(), &'static str> {
    let text: String = text.trim().to_lowercase().chars().take(MAX_KEYWORD_CHARS).collect();
    if text.is_empty() {
        return Err("Type a word or phrase first.");
    }
    if list.iter().any(|k| k.text == text) {
        return Err("That's already on your list.");
    }
    if list.len() >= MAX_KEYWORDS {
        return Err("You can add up to 50 words or phrases.");
    }
    list.push(Keyword { text, whole_word: true });
    Ok(())
}

/// The first word of the list that `text` contains.
pub fn find_word<'a>(list: &'a [Keyword], text: &str) -> Option<&'a Keyword> {
    if list.is_empty() || text.is_empty() {
        return None;
    }
    let hay = text.to_lowercase();
    list.iter().find(|k| !k.text.is_empty() && occurs(&hay, &k.text, k.whole_word))
}

/// Every start position (not `match_indices`: an overlapping earlier hit must not hide a whole-word one).
fn occurs(hay: &str, needle: &str, whole: bool) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut from = 0;
    while let Some(i) = hay[from..].find(needle) {
        let (s, e) = (from + i, from + i + needle.len());
        if !whole || (!hay[..s].chars().next_back().is_some_and(word) && !hay[e..].chars().next().is_some_and(word)) {
            return true;
        }
        from = s + hay[s..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct QuietHours {
    pub enabled: bool,
    /// Bit 0 Monday .. bit 6 Sunday: the days a quiet period starts on.
    pub days: u8,
    /// Local minutes after midnight (30-minute steps in the UI). start == end: never.
    pub start: u16,
    pub end: u16,
    /// Paused by hand (tray, account menu) until this Unix time (s).
    pub paused_until: Option<i64>,
}

impl Default for QuietHours {
    fn default() -> Self {
        Self { enabled: false, days: 0x7F, start: 22 * 60, end: 7 * 60, paused_until: None }
    }
}

impl QuietHours {
    /// Is a quiet period running at `minute` of a `weekday` (0 = Monday)? An overnight period
    /// belongs to the day it starts on.
    pub fn scheduled(&self, weekday: u32, minute: u16) -> bool {
        if !self.enabled || self.start == self.end {
            return false;
        }
        let on = |d: u32| self.days & (1 << (d % 7)) != 0;
        if self.start < self.end {
            on(weekday) && (self.start..self.end).contains(&minute)
        } else {
            (on(weekday) && minute >= self.start) || (on((weekday + 6) % 7) && minute < self.end)
        }
    }

    pub fn paused(&self, now: i64) -> bool {
        self.paused_until.is_some_and(|t| now < t)
    }

    pub fn quiet_at(&self, now: DateTime<Local>) -> bool {
        self.paused(now.timestamp()) || self.scheduled(now.weekday().num_days_from_monday(), (now.hour() * 60 + now.minute()) as u16)
    }

    /// Rustcord's notifications and alerting sounds are silent now (the one call other code makes).
    pub fn quiet_now(&self) -> bool {
        self.quiet_at(Local::now())
    }

    /// When the current quiet ends: the later of the pause and the scheduled period (both
    /// contain now, so their union is contiguous); None when not quiet.
    pub fn until(&self, now: DateTime<Local>) -> Option<DateTime<Local>> {
        let minute = (now.hour() * 60 + now.minute()) as u16;
        let paused = self.paused_until.filter(|&t| now.timestamp() < t).and_then(|t| Local.timestamp_opt(t, 0).single());
        let sched = self
            .scheduled(now.weekday().num_days_from_monday(), minute)
            .then(|| at(if minute >= self.end { now.date_naive() + Days::new(1) } else { now.date_naive() }, self.end))
            .flatten();
        paused.max(sched)
    }
}

/// Local `minute` of the day on `day`; None when no such local time exists (a clock change).
pub fn at(day: NaiveDate, minute: u16) -> Option<DateTime<Local>> {
    Local.from_local_datetime(&day.and_hms_opt((minute / 60).into(), (minute % 60).into(), 0)?).earliest()
}

/// "Until tomorrow": 08:00 the next morning (before 05:00: today's 08:00).
pub fn tomorrow_morning(now: DateTime<Local>) -> DateTime<Local> {
    let day = if now.hour() < 5 { now.date_naive() } else { now.date_naive() + Days::new(1) };
    at(day, 8 * 60).unwrap_or(now + TimeDelta::hours(8))
}

/// "14:30", "08:00 tomorrow", later "Mon 07:00" (24-hour, as the chat's times).
pub fn time_label(t: DateTime<Local>, now: DateTime<Local>) -> String {
    let days = (t.date_naive() - now.date_naive()).num_days();
    match days {
        0 => t.format("%H:%M").to_string(),
        1 => t.format("%H:%M tomorrow").to_string(),
        _ => t.format("%a %H:%M").to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_trim_lowercase_and_drop_duplicates() {
        let mut list = vec![Keyword { text: "  Rust ".into(), whole_word: true }, Keyword { text: "rust".into(), whole_word: false }, Default::default()];
        normalize_words(&mut list);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].text, "rust");
        assert!(list[0].whole_word);
        let mut a = KeywordAlerts { keywords: list, ..Default::default() };
        assert!(a.covers(Id(1), Id(2), None), "everywhere");
        a.everywhere = false;
        a.places = vec![Id(2)];
        assert!(a.covers(Id(1), Id(2), None) && !a.covers(Id(1), Id(3), None));
        assert_eq!(a.add(" rust ").unwrap_err(), "That's already on your list.");
    }

    #[test]
    fn whole_words_do_not_match_inside_a_word() {
        let words = vec![Keyword { text: "rust".into(), whole_word: true }, Keyword { text: "car".into(), whole_word: false }];
        assert!(find_word(&words, "I like Rust!").is_some());
        assert!(find_word(&words, "rustacean").is_none());
        assert!(find_word(&words, "careful").is_some(), "not a whole word");
        assert!(find_word(&words, "RUSTACEAN rust").is_some());
        assert!(find_word(&[], "rust").is_none());
    }

    #[test]
    fn quiet_hours_run_by_day_and_over_midnight() {
        let day = QuietHours { enabled: true, days: 0b0000001, start: 9 * 60, end: 17 * 60, paused_until: None };
        assert!(day.scheduled(0, 10 * 60) && !day.scheduled(1, 10 * 60) && !day.scheduled(0, 18 * 60));
        let night = QuietHours { start: 22 * 60, end: 7 * 60, ..day.clone() };
        assert!(night.scheduled(0, 23 * 60) && !night.scheduled(0, 6 * 60), "Monday night starts Monday evening");
        assert!(night.scheduled(1, 6 * 60), "and ends Tuesday morning");
        assert!(!night.scheduled(0, 8 * 60));
        assert!(!QuietHours { start: 60, end: 60, ..night.clone() }.scheduled(0, 60));
        assert!(!QuietHours { enabled: false, ..night }.scheduled(0, 23 * 60));
    }

    #[test]
    fn a_pause_keeps_the_notifications_silent() {
        let q = QuietHours { paused_until: Some(100), ..Default::default() };
        assert!(q.paused(99) && !q.paused(100));
    }
}
