//! The PROJECT tab: `Save`, `Save New` and `Quick Render`, then the `Project info`, `Metadata` and `Performance`
//! sections, scrolling as one page. `View project versions` (#69) ends the Metadata section, before `Performance`.
//! #139: the Metadata section also has `Album:`, `Genre:`, `Year:` and `Comment:` after `Author:`, and `Write tags on
//! export` (a setting, not the song's) after the fields: renders write them as tags.
//!
//! The tab shows a [`ProjectInfo`] the app fills in. It edits the metadata texts in place and reports everything else
//! as a [`MainMenuAction`].
//!
//! The section headers end in a colon (`Project info:`, `Metadata:`, `Performance:`), and a divider (1 px `text`
//! α 0.18) sits in the gap above `Metadata:` and `Performance:`.
//!
//! Everything is 2 U in from each side of the page (0.5 U on a page under 20 U wide), as SETTINGS' column (#78). The page
//! is the menu panel; the tabs' content is inset 0.5 U from it. The Performance section: the header row, then one block
//! (status line, load bar, graph, footer; [`crate::ui::performance`]) across the column, 5 U tall. A request to show the
//! block ([`ProjectTab::show_performance`], the CPU / RAM labels' tap) scrolls it into view with a 1.5 U margin
//! ([`scroll_to`]).
//!
//! Hide and Lock, from the song's META@256 time spent and META@776 lock:
//! - While the time spent is negative, the Time spent, Project started on and Project last saved on values show
//!   `Hidden`; if the song is also locked, those three rows go.
//! - `Hide` shows when unlocked with a time spent ≥ 0, `Reset` when unlocked with a time spent > 0.
//! - When locked, Title, Author and Online link stay but are read-only, the Online link row (label and field) hides
//!   while the link is empty, and the `Lock metadata forever` button hides. The tag fields (#139: Album, Genre, Year,
//!   Comment) lock as the link does.
//! - `Open` shows whenever the link is non-empty, locked or not.

mod desk;
pub(super) use desk::{clock, day, share};

use eframe::egui::{Id, Pos2, Rect, Ui};

use super::{MainMenuAction, scroll, text_field};
use crate::ui::UiCtx;
use crate::ui::performance::Performance;
use crate::ui::popup::{self, PopupItem};
use crate::ui::scroller::Scroller;

// Sizes in U.
const SCROLL_MARGIN: f32 = 1.5;

/// The lowest and highest tempo the `-` / `+` buttons reach, in BPM: the tempo dial's range.
pub const TEMPO_RANGE: (f64, f64) = (10.0, 999.0);
/// `META` text lengths in bytes, less the terminating zero.
const TEXT_LIMIT: usize = 255;
const LINK_LIMIT: usize = 2047;

/// What the PROJECT tab shows. The app fills it in; the tab edits `title`, `author` and `link` in place.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectInfo {
    /// The song's name, its file's: what the app's look shows at the top of SONGS and PROJECT.
    pub name: String,
    /// `Project Length:`, in seconds.
    pub length_secs: f64,
    /// `Time spent on project:`, in seconds: META@256, negative once hidden (`Hide`).
    pub time_spent_secs: f64,
    /// `Project started on:` and `Project last saved on:`, in seconds since 1970 in local time (they are shown as
    /// given, with no time zone applied).
    pub started_on: Option<i64>,
    pub last_saved_on: Option<i64>,
    pub tempo_bpm: f64,
    /// The audio output's sample rate, while audio runs.
    pub sample_rate: Option<u32>,
    /// The project's sample rate (PR #87, `Song::sample_rate`): 0 follows the output.
    pub project_rate: u32,
    /// `Title:`, `Author:` and `Online link:`: META@520 (the display title, not the file name), @264 and @777.
    pub title: String,
    pub author: String,
    pub link: String,
    /// #139: `Album:`, `Genre:`, `Year:` and `Comment:` (the song's `HDTg`), and the `Write tags on export` setting.
    pub album: String,
    pub genre: String,
    pub year: String,
    pub comment: String,
    pub write_tags: bool,
    /// The song's META@776 lock (`Lock metadata forever` was confirmed): the texts are read-only, and `Hide`, `Reset`
    /// and the lock button are gone.
    pub metadata_locked: bool,
    /// The performance monitor's data: the block's status line, bar, graph and footer.
    pub performance: Performance,
}

impl Default for ProjectInfo {
    fn default() -> Self {
        Self {
            name: String::new(),
            length_secs: 0.0,
            time_spent_secs: 0.0,
            started_on: None,
            last_saved_on: None,
            tempo_bpm: 140.0,
            sample_rate: None,
            project_rate: 0,
            title: String::new(),
            author: String::new(),
            link: String::new(),
            album: String::new(),
            genre: String::new(),
            year: String::new(),
            comment: String::new(),
            write_tags: true,
            metadata_locked: false,
            performance: Performance::default(),
        }
    }
}

/// A duration as `13m 2s`, and from one hour on as `1h 2m 3s`.
pub fn duration(secs: u64) -> String {
    let (h, m, s) = (secs / 3600, secs / 60 % 60, secs % 60);
    if h > 0 {
        format!("{h}h {m}m {s}s")
    } else {
        format!("{m}m {s}s")
    }
}

/// A time in seconds since 1970 as `META` writes it: `2026-10-10 23:55:03`.
pub fn meta_time(secs: i64) -> String {
    let ((year, month, day), time) = civil(secs);
    let (h, m, s) = (time / 3600, time / 60 % 60, time % 60);
    format!("{year:04}-{month:02}-{day:02} {h:02}:{m:02}:{s:02}")
}

/// A `META` time (`YYYY-MM-DD HH:MM:SS`, or with dashes in the time as `created` has them) in seconds since 1970;
/// `None` for anything else ("?", "Never / demo project").
pub fn meta_secs(text: &str) -> Option<i64> {
    let (date, time) = text.split_once(' ')?;
    let parts = |s: &str, sep: &[char]| -> Option<[i64; 3]> {
        let v: Vec<i64> = s
            .split(sep)
            .map(|p| p.parse::<u32>().ok().map(i64::from))
            .collect::<Option<_>>()?;
        v.try_into().ok()
    };
    let ([y, mo, d], [h, mi, s]) = (parts(date, &['-'])?, parts(time, &[':', '-'])?);
    let valid = (1..=12).contains(&mo) && (1..=31).contains(&d) && h < 24 && mi < 60 && s < 60;
    // Days since 1970-01-01 from a civil date (H. Hinnant's `days_from_civil`), with years starting in March.
    let y = y - i64::from(mo <= 2);
    let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
    let doy = (153 * ((mo + 9) % 12) + 2) / 5 + d - 1;
    let days = era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
    valid.then_some(days * 86_400 + h * 3600 + mi * 60 + s)
}

/// Seconds since 1970 as ((year, month, day), seconds into the day).
fn civil(secs: i64) -> ((i64, i64, i64), i64) {
    let (days, time) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Days since 1970-01-01 to a civil date (H. Hinnant's `civil_from_days`), with years starting in March.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    ((year, month, day), time)
}

/// `n` with a comma between thousands: `48,000`.
pub fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, d) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(d);
    }
    out
}

/// The address `Open` opens for the online `link`, which comes from the song file: an `http://` / `https://` address
/// (any case; with neither, `https://` goes in front) whose host is a plain domain or a dotted IPv4 address, with an
/// optional port, no user info, and no whitespace, control character or `\` anywhere. Anything else is `None` and
/// opens nothing: the browser opener takes text that is no valid URL as a local file path.
// ponytail: a hand check, as the `url` crate is no direct dependency: ASCII hosts only, no punycode or IPv6.
// Native builds also turn on `webbrowser`'s `hardened` feature, which refuses whatever is no http(s) URL.
pub fn link_url(link: &str) -> Option<String> {
    let link = link.trim();
    let web = ["http://", "https://"].iter().any(|s| {
        link.get(..s.len())
            .is_some_and(|p| p.eq_ignore_ascii_case(s))
    });
    let url = match web {
        true => link.to_owned(),
        false => format!("https://{link}"),
    };
    if url
        .chars()
        .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
    {
        return None;
    }
    let rest = &url[url.find("://")? + 3..];
    let authority = rest.split(['/', '?', '#']).next()?;
    let (host, port) = match authority.split_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (authority, None),
    };
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let port_ok = port.is_none_or(|p| digits(p) && p.parse::<u16>().is_ok());
    let labels: Vec<&str> = host.split('.').collect();
    // Four decimal numbers up to 255, without leading zeros (which would read as octal).
    let ipv4 = labels.len() == 4
        && (labels.iter())
            .all(|l| digits(l) && l.parse::<u8>().is_ok() && (*l == "0" || !l.starts_with('0')));
    // Letters, digits and inner hyphens, and no punycode (`xn--`, which may be invalid); the last label starts with a
    // letter, or the host would read as a number.
    let label = |l: &&str| {
        !l.is_empty()
            && !l.starts_with('-')
            && !l.ends_with('-')
            && !l.get(..4).is_some_and(|p| p.eq_ignore_ascii_case("xn--"))
            && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    };
    let domain = labels.iter().all(label)
        && labels
            .last()
            .is_some_and(|l| l.starts_with(|c: char| c.is_ascii_alphabetic()));
    (port_ok && (ipv4 || domain)).then_some(url)
}

/// The tempo one BPM down (`-1.0`) or up (`1.0`), kept in [`TEMPO_RANGE`].
pub fn tempo_step(bpm: f64, step: f64) -> f64 {
    (bpm + step).clamp(TEMPO_RANGE.0, TEMPO_RANGE.1)
}

/// The PROJECT tab's state.
#[derive(Default)]
pub(super) struct ProjectTab {
    scroll: f32,
    /// The page's touch and fling ([`scroll`]).
    kinetic: Scroller,
    /// The page's height in the last frame, for the scroll range.
    content_h: f32,
    /// The Performance block is to be scrolled into view ([`Self::show_performance`]).
    scroll_to_performance: bool,
    /// PR #87: the `Samplerate:` dropdown is open, centred here.
    rate_popup: Option<Pos2>,
}

impl ProjectTab {
    /// Scrolls the Performance block into view as the tab draws next (the CPU / RAM labels' tap).
    pub(super) fn show_performance(&mut self) {
        self.scroll_to_performance = true;
    }
}

/// The scroll offset that brings the block spanning `top..bottom` of the page's content into a view `view_h` tall that
/// is at `offset`, with `margin` kept on both sides: none when block and margin are in view; the block's top - margin
/// at the view's top when it is above; otherwise its bottom + margin at the view's bottom. Kept in `0..=max`.
pub(super) fn scroll_to(
    offset: f32,
    view_h: f32,
    (top, bottom): (f32, f32),
    margin: f32,
    max: f32,
) -> f32 {
    let (lo, hi) = (top - margin, bottom + margin);
    let target = if lo >= offset && hi <= offset + view_h {
        offset
    } else if lo < offset {
        lo
    } else {
        hi - view_h
    };
    target.clamp(0.0, max)
}

impl ProjectTab {
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        cx: &UiCtx,
        area: Rect,
        info: &mut ProjectInfo,
    ) -> Option<MainMenuAction> {
        self.show_desk(ui, cx, area, info)
    }

    /// PR #87: the `Samplerate:` dropdown over the page: the output's own rate (0), or one of the project rates.
    fn rate_menu(
        &mut self,
        ui: &Ui,
        cx: &UiCtx,
        area: Rect,
        info: &ProjectInfo,
    ) -> Option<MainMenuAction> {
        let id = Id::new("main_menu_project");
        let mut action = None;
        if let Some(at) = self.rate_popup {
            let rates = std::iter::once(0).chain(crate::song::SAMPLE_RATES);
            let items: Vec<PopupItem<u32>> = rates
                .enumerate()
                .map(|(i, r)| PopupItem {
                    current: r == info.project_rate,
                    ..PopupItem::new(
                        r,
                        0,
                        i,
                        if r == 0 {
                            "Output".into()
                        } else {
                            rate_text(r)
                        },
                    )
                })
                .collect();
            // Its own id: the popup's area must not take the button's (a widget keeps one layer a frame).
            let result = popup::show(
                &ui.ctx().clone(),
                id.with("sample_rate popup"),
                at,
                area,
                &items,
                cx,
            );
            if let Some(r) = result.selected.filter(|&r| r != info.project_rate) {
                action = Some(MainMenuAction::SetSampleRate(r));
            }
            if result.close {
                self.rate_popup = None;
            }
        }
        action
    }
}

/// A sample rate as the `Samplerate:` row shows it: `48,000 Hz`.
fn rate_text(rate: u32) -> String {
    format!("{} Hz", thousands(rate.into()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_count_minutes_and_seconds_then_hours() {
        assert_eq!(duration(0), "0m 0s");
        assert_eq!(duration(2), "0m 2s");
        assert_eq!(duration(13 * 60 + 2), "13m 2s");
        assert_eq!(duration(3599), "59m 59s");
        assert_eq!(duration(3600), "1h 0m 0s");
        assert_eq!(duration(3600 + 2 * 60 + 3), "1h 2m 3s");
    }

    #[test]
    fn meta_times_are_written_with_colons_and_read_with_either() {
        assert_eq!(meta_time(1_791_676_503), "2026-10-10 23:55:03");
        assert_eq!(meta_time(951_825_600), "2000-02-29 12:00:00");
        assert_eq!(meta_time(-1), "1969-12-31 23:59:59");
        // `modified` has colons, `created` dashes in the time.
        assert_eq!(meta_secs("2026-10-10 23:55:03"), Some(1_791_676_503));
        assert_eq!(meta_secs("2026-10-10 23-55-03"), Some(1_791_676_503));
        assert_eq!(meta_secs("2000-02-29 12:00:00"), Some(951_825_600));
        assert_eq!(meta_secs("1969-12-31 23:59:59"), Some(-1));
        for bad in [
            "?",
            "Never / demo project",
            "",
            "2026-10-10",
            "2026-13-01 00:00:00",
            "2026-10-10 24:00:00",
            "2026-10-10 23:55:03:01",
            "2026-10-10 -1:00:00",
        ] {
            assert_eq!(meta_secs(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn thousands_are_separated_by_commas() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1000), "1,000");
        assert_eq!(thousands(48_000), "48,000");
        assert_eq!(thousands(1_234_567), "1,234,567");
    }

    #[test]
    fn scroll_to_brings_the_block_into_view_with_a_margin_as_screens_md_says() {
        // (offset, view height, block span, margin, max) -> offset. In view with its margin: none. Above the view: its
        // top - margin goes to the view's top. Otherwise its bottom + margin goes to the view's bottom. Clamped.
        let v = |offset, span, max| scroll_to(offset, 300.0, span, 48.0, max);
        assert_eq!(v(100.0, (150.0, 250.0), 900.0), 100.0, "in view");
        assert_eq!(
            v(100.0, (110.0, 250.0), 900.0),
            62.0,
            "the margin above is out of view: top - margin to the top"
        );
        assert_eq!(v(100.0, (20.0, 80.0), 900.0), 0.0, "above, clamped at 0");
        assert_eq!(
            v(0.0, (500.0, 600.0), 900.0),
            348.0,
            "below: bottom + margin to the bottom"
        );
        assert_eq!(
            v(0.0, (500.0, 600.0), 300.0),
            300.0,
            "below, clamped to the range"
        );
        assert_eq!(
            v(100.0, (150.0, 380.0), 900.0),
            128.0,
            "its bottom's margin is out of view"
        );
        assert_eq!(
            v(100.0, (150.0, 350.0), 900.0),
            100.0,
            "the margin just fits"
        );
    }

    #[test]
    fn the_scroll_margin_is_1_5_u() {
        // The CPU / RAM tap scrolls the block into view with a 1.5 U margin on all sides.
        assert_eq!(SCROLL_MARGIN, 1.5);
    }

    #[test]
    fn tempo_steps_stay_in_range() {
        assert_eq!(tempo_step(140.0, 1.0), 141.0);
        assert_eq!(tempo_step(140.5, -1.0), 139.5);
        assert_eq!(tempo_step(TEMPO_RANGE.0, -1.0), TEMPO_RANGE.0);
        assert_eq!(tempo_step(TEMPO_RANGE.1, 1.0), TEMPO_RANGE.1);
    }
}
