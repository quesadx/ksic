//! Read-only calendar data for the month and week views.
//!
//! One vdir collection at `<vault>/calendar` is loaded into flat, sorted items. The view
//! needs the covered range, an optional wall time and a label; it never writes the store.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use app_calendar::{
    CalendarEvent, CalendarStore, EventEnd, EventStatus, EventTime, Occurrence, StoreError,
};
use jiff::Span;
use jiff::civil::{Date, Time};
use jiff::tz::TimeZone;

/// Local calendar collection inside the vault.
///
/// shortcut: one fixed collection at the vault root, upgrade when settings or vdir
/// discovery can choose another calendar folder.
pub(crate) const CALENDAR_DIR: &str = "calendar";

/// How far either side of today series occurrences load.
// shortcut: two years, so a long daily series is not thousands of items; widen when
// browsing further than that is real.
fn window_span() -> Span {
    Span::new().years(2)
}

pub(crate) const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// What every occurrence of one event shares. A series of 1,460 days holds one of these,
/// not 1,460 copies of its strings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ItemEvent {
    /// Resource that holds this event, needed to edit it.
    pub name: String,
    pub uid: String,
    pub summary: String,
    pub recurring: bool,
    /// A moved occurrence (`RECURRENCE-ID`): it shares its file and UID with the series,
    /// so deleting it deletes the series.
    pub moved: bool,
    /// Vault-relative note or folder linked to the event (D-0040).
    pub link: Option<String>,
    /// Free-text categories from `CATEGORIES`.
    pub categories: Vec<String>,
    /// `LOCATION`, shown beside the time in the Day list.
    pub location: Option<String>,
}

/// One occurrence: the event's shared fields (reached through `Deref`, so `item.uid` reads
/// as before) and what differs per day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CalendarItem {
    event: Arc<ItemEvent>,
    /// The first day the stored occurrence covers.
    pub start: Date,
    /// The last day it covers; equal to `start` for a one-day event.
    pub last: Date,
    /// `HH:MM` on the viewer's clock; `None` for all-day events. One string per distinct
    /// minute of the day for the whole load (see [`Clocks`]).
    pub time: Option<Arc<str>>,
    /// This occurrence's start as written in the file (midnight for all-day), which
    /// "Skip this one" writes as the EXDATE.
    pub occurrence: jiff::civil::DateTime,
}

impl std::ops::Deref for CalendarItem {
    type Target = ItemEvent;

    fn deref(&self) -> &ItemEvent {
        &self.event
    }
}

/// `HH:MM` strings, one allocation per distinct minute instead of one per occurrence.
#[derive(Default)]
struct Clocks(HashMap<(i8, i8), Arc<str>>);

impl Clocks {
    fn get(&mut self, time: Time) -> Arc<str> {
        self.0
            .entry((time.hour(), time.minute()))
            .or_insert_with(|| time.strftime("%H:%M").to_string().into())
            .clone()
    }
}

/// The leaf a link chip shows: a folder name or a note stem.
pub(crate) fn link_label(link: &str) -> String {
    let leaf = link
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(link);
    leaf.strip_suffix(".md").unwrap_or(leaf).to_owned()
}

impl CalendarItem {
    fn is_multi_day(&self) -> bool {
        self.last > self.start
    }

    /// Whether a list of `day` shows this item with a time: it starts that day and is
    /// not all-day. Its later days carry no time.
    pub(crate) fn starts_timed_on(&self, day: Date) -> bool {
        self.start == day && self.time.is_some()
    }

    /// Whether the item survives the calendar's category filter.
    pub(crate) fn has_category(&self, category: Option<&str>) -> bool {
        category.is_none_or(|category| {
            self.categories
                .iter()
                .any(|item| item.eq_ignore_ascii_case(category))
        })
    }

    /// The label for one covered day: the start day carries the time, later days only
    /// the title. Markers (repeats, continued) are drawn as icons or said by
    /// [`label_on`](Self::label_on), never typed as glyphs.
    pub(crate) fn text_on(&self, date: Date) -> String {
        if self.is_multi_day() && date != self.start {
            self.summary.clone()
        } else {
            item_text(self)
        }
    }

    /// What a screen reader gets for one covered day: the label and its markers in words.
    pub(crate) fn label_on(&self, date: Date) -> String {
        let mut label = self.text_on(date);
        if self.recurring {
            label.push_str(", repeats");
        }
        if self.is_multi_day() && date != self.start {
            label.push_str(", continued");
        }
        label
    }

    /// Whether the grid draws this on a band: all-day and multi-day events, which have
    /// no time to lead their line.
    pub(crate) fn is_band(&self) -> bool {
        self.time.is_none() || self.is_multi_day()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct CalendarData {
    /// Sorted by start day (see [`load`]); `events_on` and `next_per_event` rely on it.
    pub items: Vec<CalendarItem>,
    /// Malformed resources or events, one line each; the rest still load.
    pub warnings: Vec<String>,
    /// `<vault>/calendar` does not exist yet.
    pub missing: bool,
    /// Stored events, not occurrences: a series counts once. Answered every frame by the
    /// status bar, so it is counted once at load.
    event_count: usize,
    /// Categories present in the loaded events, case-insensitively unique and sorted;
    /// the calendar header reads it every frame.
    categories: Vec<String>,
    /// The longest span in days any item covers, so a day's items start no earlier than
    /// that many days before it.
    max_span: i32,
}

impl CalendarData {
    /// Sort the items and cache what every frame asks of the whole set.
    fn finish(&mut self) {
        self.items.sort_by(|a, b| {
            a.start
                .cmp(&b.start)
                .then_with(|| a.time.cmp(&b.time))
                .then_with(|| a.summary.cmp(&b.summary))
        });
        self.event_count = self
            .items
            .iter()
            .map(|item| (&item.name, &item.uid))
            .collect::<HashSet<_>>()
            .len();
        self.max_span = self
            .items
            .iter()
            .map(|item| (item.last - item.start).get_days())
            .max()
            .unwrap_or(0);
        // The first spelling of each category, in the order the items hold it.
        let mut first: BTreeMap<String, &String> = BTreeMap::new();
        for category in self.items.iter().flat_map(|item| &item.categories) {
            first.entry(category.to_lowercase()).or_insert(category);
        }
        self.categories = first.into_values().cloned().collect();
    }

    /// The items whose start is no later than `date` and, in sorted order, no earlier than
    /// the longest span before it: the only ones that can cover it.
    fn candidates(&self, date: Date) -> &[CalendarItem] {
        let earliest = date
            .checked_sub(Span::new().days(self.max_span))
            .unwrap_or(Date::MIN);
        let from = self.items.partition_point(|item| item.start < earliest);
        let to = self.items.partition_point(|item| item.start <= date);
        &self.items[from..to]
    }

    pub(crate) fn events_on(&self, date: Date) -> impl Iterator<Item = &CalendarItem> {
        self.candidates(date)
            .iter()
            .filter(move |item| date <= item.last)
    }

    /// The next occurrence of each event that has not ended by `now` and passes `keep`,
    /// soonest first. A weekly lecture is one row, not one per week, and once today's
    /// lecture has started the row moves on to the next one.
    pub(crate) fn next_per_event(
        &self,
        now: jiff::civil::DateTime,
        keep: impl Fn(&CalendarItem) -> bool,
    ) -> Vec<&CalendarItem> {
        let today = now.date();
        let clock = now.strftime("%H:%M").to_string();
        // shortcut: "started" stands in for "ended", since rows carry no end time; upgrade
        // when CalendarItem keeps its end.
        let started = |item: &CalendarItem| {
            item.recurring
                && item.start == today
                && item
                    .time
                    .as_deref()
                    .is_some_and(|time| time < clock.as_str())
        };
        // Items that cannot reach today (they start before it and end before it) are
        // skipped by position; the ones after today are the "later" occurrences.
        let from = self.items.partition_point(|item| {
            item.start
                < today
                    .checked_sub(Span::new().days(self.max_span))
                    .unwrap_or(Date::MIN)
        });
        let after = self.items.partition_point(|item| item.start <= today);
        let has_later = |item: &CalendarItem| {
            self.items[after..]
                .iter()
                .any(|later| later.name == item.name && later.uid == item.uid)
        };
        let mut seen = HashSet::new();
        self.items[from..]
            .iter()
            .filter(|item| item.last >= today && keep(item))
            .filter(|item| !(started(item) && has_later(item)))
            .filter(|item| seen.insert((&item.name, &item.uid)))
            .collect()
    }

    /// The occurrence to show for event `uid`: its next one, else its latest.
    pub(crate) fn event_item(&self, uid: &str) -> Option<&CalendarItem> {
        let now = jiff::ZonedDateTime::now().datetime();
        self.next_per_event(now, |item| item.uid == uid)
            .into_iter()
            .next()
            .or_else(|| self.items.iter().rev().find(|item| item.uid == uid))
    }

    /// Stored events, not occurrences: a series counts once.
    pub(crate) fn event_count(&self) -> usize {
        self.event_count
    }

    /// Categories present in the loaded events, case-insensitively unique and sorted.
    pub(crate) fn categories(&self) -> &[String] {
        &self.categories
    }
}

/// One line of a day cell or week column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot<'a> {
    /// An all-day or multi-day event drawn as a bar. `open_left` and `open_right` say
    /// the event goes on past that edge (the previous or next day of the row, or a
    /// neighbouring week), so the bar runs flush to the cell edge there.
    Bar {
        item: &'a CalendarItem,
        /// The first day of this bar in the row: it carries the title.
        named: bool,
        open_left: bool,
        open_right: bool,
    },
    /// A lane another day's bar uses, kept so a span stays on one row all week.
    Gap,
    /// A timed one-day event, a plain line under the bars.
    Line(&'a CalendarItem),
}

impl Slot<'_> {
    /// Whether the slot is an event (a gap is only space).
    pub(crate) fn is_event(&self) -> bool {
        !matches!(self, Slot::Gap)
    }
}

/// The lines of each day of one Monday-first `week`: bars first, each on the same lane
/// every day it covers, then timed events by time. One lane per overlapping span, as
/// few as fit, so a span reads as one row across the week.
pub(crate) fn week_slots<'a>(
    data: &'a CalendarData,
    week: &[Date],
    category: Option<&str>,
) -> Vec<Vec<Slot<'a>>> {
    let (Some(&first), Some(&last)) = (week.first(), week.last()) else {
        return Vec::new();
    };
    // Each bar once, over the part of the row it covers.
    let mut bars: Vec<(&CalendarItem, Date, Date)> = Vec::new();
    for day in week {
        for item in data
            .events_on(*day)
            .filter(|item| item.is_band() && item.has_category(category))
        {
            let key = |other: &&CalendarItem| {
                other.name == item.name && other.uid == item.uid && other.start == item.start
            };
            if !bars.iter().any(|(seen, _, _)| key(seen)) {
                bars.push((item, item.start.max(first), item.last.min(last)));
            }
        }
    }
    // Longest first within a start day, so the long bar keeps the top lane.
    bars.sort_by(|a, b| {
        a.1.cmp(&b.1)
            .then(b.2.cmp(&a.2))
            .then_with(|| a.0.summary.cmp(&b.0.summary))
    });
    let mut lane_ends: Vec<Date> = Vec::new();
    let lanes: Vec<usize> = bars
        .iter()
        .map(
            |(_, from, to)| match lane_ends.iter().position(|end| end < from) {
                Some(lane) => {
                    lane_ends[lane] = *to;
                    lane
                }
                None => {
                    lane_ends.push(*to);
                    lane_ends.len() - 1
                }
            },
        )
        .collect();
    week.iter()
        .map(|&day| {
            let mut slots: Vec<Slot> = Vec::new();
            let depth = bars
                .iter()
                .zip(&lanes)
                .filter(|((_, from, to), _)| *from <= day && day <= *to)
                .map(|(_, lane)| lane + 1)
                .max()
                .unwrap_or(0);
            for lane in 0..depth {
                let bar = bars
                    .iter()
                    .zip(&lanes)
                    .find(|((_, from, to), at)| **at == lane && *from <= day && day <= *to);
                slots.push(match bar {
                    Some(((item, from, _), _)) => Slot::Bar {
                        item,
                        named: day == *from,
                        open_left: day > item.start,
                        open_right: day < item.last,
                    },
                    None => Slot::Gap,
                });
            }
            slots.extend(
                data.events_on(day)
                    .filter(|item| !item.is_band() && item.has_category(category))
                    .map(Slot::Line),
            );
            slots
        })
        .collect()
}

/// The scheme of an event reference in a note: `[Exam - Wed 16 Dec 14:00](event:UID)`.
pub(crate) const EVENT_SCHEME: &str = "event:";

/// An event's reference link, with the UID escaped so any imported UID stays one
/// Markdown destination.
pub(crate) fn event_reference(item: &CalendarItem) -> String {
    let mut href = String::from(EVENT_SCHEME);
    for byte in item.uid.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~@".contains(&byte) {
            href.push(byte as char);
        } else {
            href.push_str(&format!("%{byte:02X}"));
        }
    }
    let label = event_label(item).replace(['[', ']'], "");
    format!("[{label}]({href})")
}

/// The UID in an `event:` link target; `None` when it is not an event reference.
pub(crate) fn event_reference_uid(target: &str) -> Option<String> {
    let rest = target.strip_prefix(EVENT_SCHEME)?;
    let mut bytes = Vec::with_capacity(rest.len());
    let mut chars = rest.bytes();
    while let Some(byte) = chars.next() {
        if byte == b'%' {
            let hex: Vec<u8> = chars.by_ref().take(2).collect();
            bytes.push(u8::from_str_radix(std::str::from_utf8(&hex).ok()?, 16).ok()?);
        } else {
            bytes.push(byte);
        }
    }
    String::from_utf8(bytes).ok()
}

/// `Exam - Wed 16 Dec 14:00`: what the picker lists and a reference reads as.
pub(crate) fn event_label(item: &CalendarItem) -> String {
    let time = item
        .time
        .as_deref()
        .map_or(String::new(), |t| format!(" {t}"));
    format!("{} - {}{time}", item.summary, day_date(item.start))
}

pub(crate) fn item_text(item: &CalendarItem) -> String {
    let mut text = String::new();
    if let Some(time) = &item.time {
        text.push_str(time);
        text.push(' ');
    }
    text.push_str(&item.summary);
    text
}

/// Load every visible `.ics` resource. A missing folder is an empty calendar, not an
/// error; unreadable files and events are warnings so their siblings still render.
pub(crate) fn load(root: &Path) -> Result<CalendarData, String> {
    let store = match CalendarStore::open(root) {
        Ok(store) => store,
        Err(StoreError::FolderNotFound(_)) => {
            return Ok(CalendarData {
                missing: true,
                ..CalendarData::default()
            });
        }
        Err(error) => return Err(error.to_string()),
    };
    let names = store.list_calendars().map_err(|error| error.to_string())?;
    let mut data = CalendarData::default();
    let viewer = TimeZone::system();
    let mut clocks = Clocks::default();
    let today = jiff::ZonedDateTime::now().date();
    let window = (
        today.checked_sub(window_span()).unwrap_or(Date::MIN),
        today.checked_add(window_span()).unwrap_or(Date::MAX),
    );
    for name in names {
        match store.read_calendar(&name) {
            Ok(stored) => {
                // The grid only keeps what `collect` keeps, so a series stops expanding at the
                // later of the window's end and its own first window (plus a day each side
                // for the viewer's clock): a yearly series is a few dates, not ten thousand.
                let occurrences = stored.calendar.occurrences_until(|start| {
                    let own_end = start.checked_add(window_span()).unwrap_or(Date::MAX);
                    let stop = own_end.max(window.1);
                    stop.checked_add(Span::new().days(2)).unwrap_or(Date::MAX)
                });
                let mut by_uid: HashMap<&str, Vec<&Occurrence>> = HashMap::new();
                for occurrence in &occurrences {
                    by_uid.entry(&occurrence.uid).or_default().push(occurrence);
                }
                for event in stored.calendar.events() {
                    match event {
                        Ok(event) => {
                            let own = by_uid
                                .get(event.uid.as_str())
                                .map_or(&[][..], Vec::as_slice);
                            collect(&name, &event, own, &viewer, window, &mut clocks, &mut data)
                        }
                        Err(error) => data.warnings.push(format!("{name}: {error}")),
                    }
                }
            }
            Err(error) => data.warnings.push(format!("{name}: {error}")),
        }
    }
    data.finish();
    Ok(data)
}

/// A recurring event becomes one item per occurrence, each keeping the stored span; a
/// series with none left (every day skipped, or ended) shows nothing.
fn collect(
    name: &str,
    event: &CalendarEvent,
    occurrences: &[&Occurrence],
    viewer: &TimeZone,
    window: (Date, Date),
    clocks: &mut Clocks,
    data: &mut CalendarData,
) {
    if event.status == Some(EventStatus::Cancelled) {
        return;
    }
    // UTC and TZID times show on the viewer's clock, as reminders fire (D-0055).
    let shown_start = event.start.to_viewer(viewer);
    let shown_end = event.end.as_ref().map(|end| end.to_viewer(viewer));
    let zone = match &event.start {
        EventTime::DateTime { zone, .. } => Some(zone),
        EventTime::Date(_) => None,
    };
    let (start, time) = match &shown_start {
        EventTime::Date(date) => (*date, None),
        EventTime::DateTime { local, .. } => (local.date(), Some(clocks.get(local.time()))),
    };
    let summary = if event.summary.trim().is_empty() {
        "(untitled)".to_owned()
    } else {
        event.summary.clone()
    };
    let last = last_day(&shown_start, shown_end.as_ref());
    let item = CalendarItem {
        event: Arc::new(ItemEvent {
            name: name.to_owned(),
            uid: event.uid.clone(),
            summary,
            recurring: event.recurring,
            moved: event.recurrence_id.is_some(),
            link: event.link.clone(),
            categories: event.categories.clone(),
            location: event
                .location
                .clone()
                .filter(|text| !text.trim().is_empty()),
        }),
        start,
        last,
        time,
        occurrence: match &event.start {
            EventTime::Date(date) => date.to_datetime(Time::midnight()),
            EventTime::DateTime { local, .. } => *local,
        },
    };
    if !event.recurring {
        data.items.push(item);
        return;
    }
    let span = last - start;
    // A series also keeps its own first window, so a new or fixed-date series shows in
    // full wherever today is.
    let own_end = start.checked_add(window_span()).unwrap_or(Date::MAX);
    for occurrence in occurrences {
        let shown = zone.map_or(occurrence.start, |zone| {
            zone.to_viewer(occurrence.start, viewer)
        });
        let first = shown.date();
        let Ok(last) = first.checked_add(span) else {
            continue;
        };
        if !(window.0 <= last && first <= window.1) && first > own_end {
            continue;
        }
        data.items.push(CalendarItem {
            start: first,
            last,
            time: item.time.as_ref().map(|_| clocks.get(shown.time())),
            occurrence: occurrence.start,
            ..item.clone()
        });
    }
}

/// The last civil day an event covers.
///
/// All-day `DTEND` is exclusive (RFC 5545), a timed end exactly at midnight does not
/// cover the next day, and `DURATION` is resolved from the start.
pub(crate) fn last_day(start: &EventTime, end: Option<&EventEnd>) -> Date {
    let start_date = start.date();
    let Some(end) = end else {
        return start_date;
    };
    let last = match end {
        EventEnd::Date(end) => end.checked_sub(Span::new().days(1)).unwrap_or(*end),
        EventEnd::DateTime { local, .. } => last_timed_day(*local),
        EventEnd::Duration(span) => match start {
            EventTime::Date(date) => date
                .to_datetime(Time::midnight())
                .checked_add(*span)
                .map(last_timed_day)
                .unwrap_or(start_date),
            EventTime::DateTime { local, .. } => local
                .checked_add(*span)
                .map(last_timed_day)
                .unwrap_or(start_date),
        },
    };
    last.max(start_date)
}

fn last_timed_day(end: jiff::civil::DateTime) -> Date {
    let date = end.date();
    if end.time() == Time::midnight() {
        date.yesterday().unwrap_or(date)
    } else {
        date
    }
}

/// The six Monday-first weeks covering the anchor month.
pub(crate) fn month_days(anchor: Date) -> Vec<Date> {
    let first = anchor.first_of_month();
    let offset = i64::from(first.weekday().to_monday_zero_offset());
    let start = first.checked_sub(Span::new().days(offset)).unwrap_or(first);
    (0..42)
        .filter_map(|day| start.checked_add(Span::new().days(day)).ok())
        .collect()
}

/// The Monday-first week containing the anchor.
pub(crate) fn week_days(anchor: Date) -> Vec<Date> {
    let offset = i64::from(anchor.weekday().to_monday_zero_offset());
    let start = anchor
        .checked_sub(Span::new().days(offset))
        .unwrap_or(anchor);
    (0..7)
        .filter_map(|day| start.checked_add(Span::new().days(day)).ok())
        .collect()
}

pub(crate) fn month_label(anchor: Date) -> String {
    anchor.strftime("%B %Y").to_string()
}

/// The selected day in the sidebar: relative for today and tomorrow, then the
/// weekday and date so a single row still says which day it holds.
pub(crate) fn day_label(date: Date, today: Date) -> String {
    let day = day_date(date);
    if date == today {
        format!("Today - {day}")
    } else if date == today.tomorrow().unwrap_or(today) {
        format!("Tomorrow - {day}")
    } else {
        day
    }
}

/// The day's date alone, for the narrow sidebar's day header.
pub(crate) fn day_date(date: Date) -> String {
    format!(
        "{} {} {}",
        date.strftime("%a"),
        date.day(),
        date.strftime("%b")
    )
}

pub(crate) fn week_label(days: &[Date]) -> String {
    match (days.first(), days.last()) {
        // A week that crosses New Year would otherwise name only the end year.
        (Some(first), Some(last)) if first.year() != last.year() => {
            format!(
                "{} - {}",
                first.strftime("%-d %b %Y"),
                last.strftime("%-d %b %Y")
            )
        }
        (Some(first), Some(last)) => {
            format!(
                "{} - {}",
                first.strftime("%-d %b"),
                last.strftime("%-d %b %Y")
            )
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// An item with the fields these tests care about; the rest are empty.
    #[allow(clippy::too_many_arguments)]
    fn item_of(
        name: &str,
        uid: &str,
        (start, last): (Date, Date),
        time: Option<&str>,
        summary: &str,
        (recurring, moved): (bool, bool),
        link: Option<&str>,
        occurrence: jiff::civil::DateTime,
    ) -> CalendarItem {
        CalendarItem {
            event: Arc::new(ItemEvent {
                name: name.to_owned(),
                uid: uid.to_owned(),
                summary: summary.to_owned(),
                recurring,
                moved,
                link: link.map(str::to_owned),
                categories: Vec::new(),
                location: None,
            }),
            start,
            last,
            time: time.map(Arc::from),
            occurrence,
        }
    }

    #[test]
    fn an_event_reference_round_trips_any_uid() {
        let item = |uid: &str| {
            item_of(
                "a.ics",
                uid,
                (
                    jiff::civil::date(2026, 12, 16),
                    jiff::civil::date(2026, 12, 16),
                ),
                Some("14:00"),
                "Exam [final]",
                (false, false),
                None,
                jiff::civil::date(2026, 12, 16).at(14, 0, 0, 0),
            )
        };
        for uid in ["plain@ksic", "a b(c)d", "ünï/cødé%41"] {
            let reference = event_reference(&item(uid));
            let target = reference
                .rsplit_once("](")
                .expect("link")
                .1
                .trim_end_matches(')');
            assert!(!target.contains([' ', '(', ')']), "{reference}");
            assert_eq!(event_reference_uid(target).as_deref(), Some(uid));
        }
        assert!(
            event_reference(&item("x")).starts_with("[Exam final - Wed 16 Dec 14:00](event:x)")
        );
        assert_eq!(event_reference_uid("notes/a.md"), None);
    }
    use app_core::fs;

    use jiff::civil::{Weekday, date};

    fn write_calendar(root: &Path, name: &str, body: &str) {
        fs::create_dir_all(root).expect("calendar dir");
        fs::write(root.join(name), body).expect("calendar file");
    }

    fn vevent(uid: &str, start: &str, summary: &str, extra: &str) -> String {
        format!(
            "BEGIN:VEVENT\r\nUID:{uid}\r\nDTSTAMP:20261120T120000Z\r\n\
             DTSTART:{start}\r\nSUMMARY:{summary}\r\n{extra}END:VEVENT\r\n"
        )
    }

    fn calendar(events: &str) -> String {
        format!(
            "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//sic//test//EN\r\n\
             {events}END:VCALENDAR\r\n"
        )
    }

    #[test]
    fn missing_folder_is_an_empty_calendar() {
        let temp = tempfile::tempdir().expect("temp");
        let data = load(&temp.path().join("calendar")).expect("load");

        assert!(data.missing);
        assert!(data.items.is_empty());
        assert!(data.warnings.is_empty());
    }

    #[test]
    fn loads_timed_all_day_cancelled_and_recurring_events_sorted() {
        let temp = tempfile::tempdir().expect("temp");
        let root = temp.path().join("calendar");
        write_calendar(
            &root,
            "one.ics",
            &calendar(&format!(
                "{}{}{}{}",
                vevent(
                    "timed",
                    "20261125T090000",
                    "Standup",
                    "X-SIC-LINK:Uni/CS101\r\n"
                ),
                vevent("all-day", "20261125", "Release", ""),
                vevent(
                    "cancelled",
                    "20261125T100000",
                    "Cancelled",
                    "STATUS:CANCELLED\r\n"
                ),
                vevent(
                    "recurring",
                    "20261126T100000",
                    "Weekly",
                    "RRULE:FREQ=WEEKLY;COUNT=1\r\n"
                ),
            )),
        );

        let data = load(&root).expect("load");

        assert!(!data.missing);
        assert!(data.warnings.is_empty());
        assert_eq!(
            data.items,
            [
                item_of(
                    "one.ics",
                    "all-day",
                    (date(2026, 11, 25), date(2026, 11, 25)),
                    None,
                    "Release",
                    (false, false),
                    None,
                    date(2026, 11, 25).to_datetime(Time::midnight()),
                ),
                item_of(
                    "one.ics",
                    "timed",
                    (date(2026, 11, 25), date(2026, 11, 25)),
                    Some("09:00"),
                    "Standup",
                    (false, false),
                    Some("Uni/CS101"),
                    date(2026, 11, 25).at(9, 0, 0, 0),
                ),
                item_of(
                    "one.ics",
                    "recurring",
                    (date(2026, 11, 26), date(2026, 11, 26)),
                    Some("10:00"),
                    "Weekly",
                    (true, false),
                    None,
                    date(2026, 11, 26).at(10, 0, 0, 0),
                ),
            ]
        );
        assert_eq!(
            data.events_on(date(2026, 11, 25))
                .map(item_text)
                .collect::<Vec<_>>(),
            ["Release", "09:00 Standup"]
        );
    }

    #[test]
    fn malformed_resource_warns_without_hiding_siblings() {
        let temp = tempfile::tempdir().expect("temp");
        let root = temp.path().join("calendar");
        write_calendar(&root, "bad.ics", "this is not a calendar");
        write_calendar(
            &root,
            "good.ics",
            &calendar(&vevent("good", "20261125", "Good", "")),
        );

        let data = load(&root).expect("load");

        assert_eq!(data.items.len(), 1);
        assert_eq!(data.items[0].summary, "Good");
        assert_eq!(data.warnings.len(), 1);
        assert!(data.warnings[0].contains("bad.ics"));
    }

    #[test]
    fn month_grid_starts_on_monday_and_covers_six_weeks() {
        let days = month_days(date(2026, 11, 25));

        assert_eq!(days.len(), 42);
        assert_eq!(days[0], date(2026, 10, 26));
        assert_eq!(days[0].weekday(), Weekday::Monday);
        assert_eq!(days[41], date(2026, 12, 6));
        assert!(days.contains(&date(2026, 11, 1)));
        assert!(days.contains(&date(2026, 11, 30)));
    }

    #[test]
    fn week_grid_and_labels_use_the_anchor_week() {
        let days = week_days(date(2026, 11, 25));

        assert_eq!(days.len(), 7);
        assert_eq!(days[0], date(2026, 11, 23));
        assert_eq!(days[6], date(2026, 11, 29));
        assert_eq!(month_label(date(2026, 11, 25)), "November 2026");
        assert_eq!(week_label(&days), "23 Nov - 29 Nov 2026");
    }

    #[test]
    fn day_label_names_today_and_tomorrow() {
        let today = date(2026, 11, 25);

        assert_eq!(day_label(today, today), "Today - Wed 25 Nov");
        assert_eq!(
            day_label(date(2026, 11, 26), today),
            "Tomorrow - Thu 26 Nov"
        );
        assert_eq!(day_label(date(2026, 12, 1), today), "Tue 1 Dec");
        assert_eq!(day_date(date(2026, 12, 1)), "Tue 1 Dec");
    }

    #[test]
    fn link_label_shows_the_leaf_and_hides_the_note_suffix() {
        assert_eq!(link_label("Uni/2026-fall/CS101"), "CS101");
        assert_eq!(link_label("Uni/2026-fall/CS101/"), "CS101");
        assert_eq!(link_label("Uni/2026-fall/CS101/lecture.md"), "lecture");
        assert_eq!(link_label("Inbox.md"), "Inbox");
    }

    #[test]
    fn item_text_puts_time_and_recurrence_marker_before_the_summary() {
        let item = item_of(
            "one.ics",
            "one",
            (date(2026, 11, 25), date(2026, 11, 25)),
            Some("09:05"),
            "Standup",
            (true, false),
            None,
            date(2026, 11, 25).at(9, 5, 0, 0),
        );
        assert_eq!(item_text(&item), "09:05 Standup");
        assert_eq!(item.text_on(date(2026, 11, 25)), "09:05 Standup");
        assert_eq!(item.label_on(date(2026, 11, 25)), "09:05 Standup, repeats");
        assert!(!item.is_band(), "a timed one-day event leads with its time");

        let multi = CalendarItem {
            last: date(2026, 11, 26),
            ..item
        };
        assert_eq!(multi.text_on(date(2026, 11, 25)), "09:05 Standup");
        assert_eq!(multi.text_on(date(2026, 11, 26)), "Standup");
        assert_eq!(
            multi.label_on(date(2026, 11, 26)),
            "Standup, repeats, continued"
        );
        assert!(multi.is_band(), "a span is drawn as a band");
    }

    /// `events_on` and `next_per_event` read a window of the sorted items; they must give
    /// what a scan of every item gives, for spans that start long before the day.
    #[test]
    fn the_sorted_window_finds_what_a_full_scan_finds() {
        let mut data = CalendarData::default();
        for n in 0..60i64 {
            let start = date(2026, 1, 1) + Span::new().days(n * 3);
            let span = [0, 0, 1, 9, 30][n as usize % 5];
            data.items.push(item_of(
                "a.ics",
                &format!("e{}", n % 7),
                (start, start + Span::new().days(span)),
                (n % 2 == 0).then_some("09:00"),
                &format!("Event {n}"),
                (n % 3 == 0, false),
                None,
                start.at(9, 0, 0, 0),
            ));
        }
        data.finish();
        assert_eq!(data.event_count(), 7);
        for offset in 0..220 {
            let day = date(2025, 12, 1) + Span::new().days(offset);
            let scan: Vec<_> = data
                .items
                .iter()
                .filter(|item| item.start <= day && day <= item.last)
                .collect();
            assert_eq!(data.events_on(day).collect::<Vec<_>>(), scan, "{day}");
        }
        for offset in [0, 17, 90, 170, 400] {
            let now = (date(2026, 1, 1) + Span::new().days(offset)).at(12, 0, 0, 0);
            let today = now.date();
            let upcoming = data.next_per_event(now, |_| true);
            // The scan this replaced: every item, a set of the later ones, a set seen.
            let clock = now.strftime("%H:%M").to_string();
            let later: BTreeSet<_> = data
                .items
                .iter()
                .filter(|item| item.start > today)
                .map(|item| (&item.name, &item.uid))
                .collect();
            let mut seen = BTreeSet::new();
            let scan: Vec<_> = data
                .items
                .iter()
                .filter(|item| item.last >= today)
                .filter(|item| {
                    !(item.recurring
                        && item.start == today
                        && item.time.as_deref().is_some_and(|t| t < clock.as_str())
                        && later.contains(&(&item.name, &item.uid)))
                })
                .filter(|item| seen.insert((&item.name, &item.uid)))
                .collect();
            assert_eq!(upcoming, scan, "{today}");
        }
    }

    #[test]
    fn categories_are_unique_sorted_and_filter_items() {
        let temp = tempfile::tempdir().expect("temp");
        let root = temp.path().join("calendar");
        write_calendar(
            &root,
            "one.ics",
            &calendar(&format!(
                "{}{}",
                vevent("first", "20261125", "First", "CATEGORIES:Lecture,cs101\r\n",),
                vevent("second", "20261125", "Second", "CATEGORIES:Lecture\r\n",),
            )),
        );
        let data = load(&root).expect("load");

        assert_eq!(data.categories(), ["cs101", "Lecture"]);
        let lecture: Vec<_> = data
            .items
            .iter()
            .filter(|item| item.has_category(Some("Lecture")))
            .map(|item| item.summary.as_str())
            .collect();
        assert_eq!(lecture, ["First", "Second"]);
        assert_eq!(
            data.items
                .iter()
                .filter(|item| item.has_category(None))
                .count(),
            2
        );
        assert!(
            data.items
                .iter()
                .all(|item| !item.has_category(Some("Missing")))
        );
    }

    #[test]
    fn all_day_dtend_is_exclusive() {
        let temp = tempfile::tempdir().expect("temp");
        let root = temp.path().join("calendar");
        write_calendar(
            &root,
            "one.ics",
            &calendar(&vevent(
                "offsite",
                "20261125",
                "Offsite",
                "DTEND;VALUE=DATE:20261127\r\n",
            )),
        );
        let data = load(&root).expect("load");

        assert_eq!(data.items[0].start, date(2026, 11, 25));
        assert_eq!(data.items[0].last, date(2026, 11, 26));
        assert!(data.events_on(date(2026, 11, 24)).next().is_none());
        assert!(data.events_on(date(2026, 11, 25)).next().is_some());
        assert!(data.events_on(date(2026, 11, 26)).next().is_some());
        assert!(data.events_on(date(2026, 11, 27)).next().is_none());
    }

    #[test]
    fn timed_spans_exclude_an_end_at_midnight() {
        let temp = tempfile::tempdir().expect("temp");
        let root = temp.path().join("calendar");
        write_calendar(
            &root,
            "cross.ics",
            &calendar(&vevent(
                "cross",
                "20261125T220000",
                "Cross",
                "DTEND:20261126T020000\r\n",
            )),
        );
        write_calendar(
            &root,
            "midnight.ics",
            &calendar(&vevent(
                "midnight",
                "20261125T220000",
                "Midnight",
                "DTEND:20261126T000000\r\n",
            )),
        );
        let data = load(&root).expect("load");

        assert_eq!(data.items[0].last, date(2026, 11, 26));
        assert_eq!(data.items[1].last, date(2026, 11, 25));
        assert_eq!(data.events_on(date(2026, 11, 26)).count(), 1);
        assert_eq!(
            data.events_on(date(2026, 11, 26))
                .next()
                .expect("cross event")
                .uid,
            "cross"
        );
    }

    #[test]
    fn open_ended_and_duration_spans_resolve_from_the_start() {
        let temp = tempfile::tempdir().expect("temp");
        let root = temp.path().join("calendar");
        write_calendar(
            &root,
            "spans.ics",
            &calendar(&format!(
                "{}{}{}",
                vevent("open", "20261125", "Open", ""),
                vevent(
                    "timed-duration",
                    "20261125T220000",
                    "Timed",
                    "DURATION:PT4H\r\n"
                ),
                vevent("day-duration", "20261125", "Days", "DURATION:P2D\r\n"),
            )),
        );
        let data = load(&root).expect("load");

        let item = |uid: &str| data.items.iter().find(|item| item.uid == uid).expect(uid);
        assert_eq!(
            item("open").last,
            date(2026, 11, 25),
            "no end covers one day"
        );
        assert_eq!(item("timed-duration").last, date(2026, 11, 26));
        assert_eq!(
            item("day-duration").last,
            date(2026, 11, 26),
            "P2D is exclusive"
        );
    }

    #[test]
    fn next_skips_a_series_occurrence_that_started_earlier_today() {
        let temp = tempfile::tempdir().expect("temp");
        let root = temp.path().join("calendar");
        write_calendar(
            &root,
            "daily.ics",
            &calendar(&vevent(
                "daily",
                "20261125T090000",
                "Lecture",
                "RRULE:FREQ=DAILY;COUNT=5\r\n",
            )),
        );
        let data = load(&root).expect("load");
        let at = |hour| date(2026, 11, 26).at(hour, 0, 0, 0);
        assert_eq!(
            data.next_per_event(at(8), |_| true)[0].start,
            date(2026, 11, 26)
        );
        assert_eq!(
            data.next_per_event(at(15), |_| true)[0].start,
            date(2026, 11, 27)
        );
    }

    #[test]
    fn a_moved_occurrence_is_marked_so_deleting_it_asks_for_the_series() {
        let temp = tempfile::tempdir().expect("temp");
        let root = temp.path().join("calendar");
        write_calendar(
            &root,
            "series.ics",
            &calendar(&format!(
                "{}{}",
                vevent(
                    "series",
                    "20261125T100000",
                    "Series",
                    "RRULE:FREQ=WEEKLY;COUNT=3\r\n"
                ),
                vevent(
                    "series",
                    "20261203T100000",
                    "Series",
                    "RECURRENCE-ID:20261202T100000\r\n"
                ),
            )),
        );
        let data = load(&root).expect("load");
        let moved = data
            .items
            .iter()
            .find(|item| item.start == date(2026, 12, 3))
            .expect("moved occurrence");
        assert!(moved.moved && !moved.recurring);
    }

    #[test]
    fn a_recurring_multi_day_event_repeats_with_its_stored_span() {
        let temp = tempfile::tempdir().expect("temp");
        let root = temp.path().join("calendar");
        write_calendar(
            &root,
            "series.ics",
            &calendar(&vevent(
                "series",
                "20261125",
                "Series",
                "DTEND;VALUE=DATE:20261127\r\nRRULE:FREQ=WEEKLY\r\n",
            )),
        );
        let data = load(&root).expect("load");

        let item = &data.items[0];
        assert!(item.recurring);
        assert_eq!(item.start, date(2026, 11, 25));
        assert_eq!(item.last, date(2026, 11, 26));
        assert_eq!(data.events_on(date(2026, 11, 25)).count(), 1);
        assert_eq!(data.events_on(date(2026, 11, 26)).count(), 1);
        assert_eq!(data.events_on(date(2026, 12, 2)).count(), 1);
        assert_eq!(data.events_on(date(2026, 12, 3)).count(), 1);
        assert_eq!(data.events_on(date(2026, 12, 4)).count(), 0);
        assert_eq!(item.text_on(date(2026, 11, 25)), "Series");
        assert_eq!(
            item.label_on(date(2026, 11, 26)),
            "Series, repeats, continued"
        );
    }

    #[test]
    fn an_old_daily_series_still_shows_today() {
        let temp = tempfile::tempdir().expect("temp");
        let root = temp.path().join("calendar");
        write_calendar(
            &root,
            "meds.ics",
            &calendar(&vevent(
                "meds",
                "20000101T080000",
                "Meds",
                "RRULE:FREQ=DAILY\r\n",
            )),
        );
        let data = load(&root).expect("load");
        let today = jiff::ZonedDateTime::now().date();
        assert_eq!(data.events_on(today).count(), 1);
        assert!(data.items.len() < 2000, "{} items", data.items.len());
    }

    #[test]
    fn a_series_with_every_day_skipped_shows_nothing() {
        let temp = tempfile::tempdir().expect("temp");
        let root = temp.path().join("calendar");
        write_calendar(
            &root,
            "gone.ics",
            &calendar(&vevent(
                "gone",
                "20261125T100000",
                "Gone",
                "RRULE:FREQ=WEEKLY;COUNT=2\r\nEXDATE:20261125T100000\r\nEXDATE:20261202T100000\r\n",
            )),
        );
        let data = load(&root).expect("load");
        assert!(data.items.is_empty(), "{:?}", data.items);
    }

    #[test]
    fn a_span_keeps_one_lane_across_the_week_and_bars_lead_the_lines() {
        let mut data = CalendarData::default();
        let day = |d| date(2026, 11, d);
        let mut add = |uid: &str, from, to, time: Option<&str>| {
            data.items.push(item_of(
                "a.ics",
                uid,
                (day(from), day(to)),
                time,
                uid,
                (false, false),
                None,
                day(from).at(9, 0, 0, 0),
            ));
        };
        add("long", 23, 29, None);
        add("short", 24, 25, None);
        add("late", 26, 26, None);
        add("timed", 24, 24, Some("09:00"));
        // Starts the week before and ends inside this one.
        add("carried", 18, 24, None);
        data.finish();
        let week = week_days(day(23));
        let slots = week_slots(&data, &week, None);
        let name = |slot: &Slot| match slot {
            Slot::Bar { item, .. } => item.uid.clone(),
            Slot::Gap => "-".to_owned(),
            Slot::Line(item) => format!("{}:line", item.uid),
        };
        let rows: Vec<Vec<String>> = slots
            .iter()
            .map(|day| day.iter().map(name).collect())
            .collect();
        // The longest bar keeps the top lane for the whole week.
        assert_eq!(rows[0], ["long", "carried"]);
        // Tue 24: short takes a third lane; the timed line follows the bars.
        assert_eq!(rows[1], ["long", "carried", "short", "timed:line"]);
        // Wed 25: carried ended; its lane stays as a gap so short does not jump up.
        assert_eq!(rows[2], ["long", "-", "short"]);
        // Thu 26: a later bar reuses the freed lane instead of adding one.
        assert_eq!(rows[3], ["long", "late"]);
        for (day, row) in rows.iter().enumerate() {
            assert_eq!(row[0], "long", "{day}");
        }
        let Slot::Bar {
            named,
            open_left,
            open_right,
            ..
        } = slots[0][1]
        else {
            panic!("a bar");
        };
        assert!(
            named && open_left && open_right,
            "carried: opens on both sides"
        );
        let Slot::Bar {
            named,
            open_left,
            open_right,
            ..
        } = slots[2][0]
        else {
            panic!("a bar");
        };
        assert!(
            !named && open_left && open_right,
            "a middle day is open both ways"
        );
        let Slot::Bar {
            open_left,
            open_right,
            ..
        } = slots[6][0]
        else {
            panic!("a bar");
        };
        assert!(open_left && !open_right, "the last day closes on the right");
    }
}
