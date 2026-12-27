//! The sound library's download (#66), natively: SETTINGS' `Sound library` page shows [`status`] and starts it. (The app's
//! own updates from the upstream project's releases, which this module also fetched, are gone: this fork is built and handed
//! out by itself.)
//!
//! - **The sound library** ([`download_sounds`]) has its own versions and releases (`sounds-<version>`, [`sounds_url`]). The
//!   one this build was made with (`sounds/release.txt`) is what a start fetches by itself where needed. Only the parts
//!   the installed one lacks are fetched (`content::install::download`), each checked against its SHA-256. On Android it
//!   waits for Wi-Fi (an unmetered network) unless `Download sounds over mobile data` is on ([`allow_mobile_data`]).
//! - **Transfers** ([`get`]) run on worker threads, never the UI's: `curl` on the desktop (part of Windows 10 and later,
//!   macOS and Linux distributions), Android's own `HttpURLConnection` there. No HTTP or TLS crate.

use std::fs;
use std::io;
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::thread;
use std::time::Duration;

use crate::content::install::{self, Progress, SHIPPED_RELEASE};

/// The repository whose releases hold the sound library.
pub const REPO: &str = "daijro/honeydew";
/// The kept answer of the update check of earlier versions, in the app data folder.
pub const CACHE: &str = "update.json";
/// What a transfer without a network fails with.
pub const OFFLINE: &str = "No internet connection.";
/// The waits before the second, third and fourth try of a transfer, in seconds.
const RETRIES: [u64; 3] = [1, 3, 9];

/// A download's state.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Job {
    #[default]
    Idle,
    /// Bytes so far, and in all (0 while unknown).
    Running(u64, u64),
    /// Done: what to tell.
    Done(String),
    /// Why it failed.
    Failed(String),
}

impl Job {
    pub fn running(&self) -> bool {
        matches!(self, Job::Running(..))
    }

    /// `42%`, or `-` while the size is unknown.
    pub fn percent(done: u64, total: u64) -> String {
        match (done * 100).checked_div(total) {
            Some(p) => format!("{}%", p.min(100)),
            None => "-".into(),
        }
    }
}

/// How the sound library's download is getting on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Status {
    /// The sound library's download.
    pub sounds: Job,
    /// The sound library's download waits for Wi-Fi.
    pub waiting_for_wifi: bool,
    /// The progress shown is the copy of the full APK's own sounds ([`keep_sounds`]).
    pub copying_sounds: bool,
    /// The sound library's download ended since [`take_sounds_end`].
    sounds_ended: bool,
}

static STATUS: Mutex<Status> = Mutex::new(Status {
    sounds: Job::Idle,
    waiting_for_wifi: false,
    copying_sounds: false,
    sounds_ended: false,
});
/// `Download sounds over mobile data` (the app keeps it in step with its setting).
static MOBILE_DATA: AtomicBool = AtomicBool::new(false);

fn with<R>(f: impl FnOnce(&mut Status) -> R) -> R {
    f(&mut STATUS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// How the download is getting on now.
pub fn status() -> Status {
    with(|s| s.clone())
}

/// Shows `status` as if it were so (the showcase renders).
#[doc(hidden)]
pub fn show(status: Status) {
    with(|s| *s = status);
}

/// `Download sounds over mobile data`: the sound library's download goes on over a metered network.
pub fn allow_mobile_data(on: bool) {
    MOBILE_DATA.store(on, Relaxed);
}

/// The full APK's own sounds copied into the sound library's folder, so that only the parts that changed are downloaded
/// (`install::keep_apk_library`), on this worker. What could not be kept is downloaded.
#[cfg(target_os = "android")]
fn keep_sounds(tell: impl Fn(u64, u64)) -> Option<()> {
    /// Room kept free beside the sounds.
    const MARGIN: u64 = 64 << 20;
    let target = install::dir()?;
    let free = crate::android::usable_space()?;
    let progress = Progress::default();
    let kept = thread::scope(|scope| {
        let copy = scope.spawn(|| install::keep_apk_library(&target, free, MARGIN, &progress));
        while !copy.is_finished() {
            with(|s| s.copying_sounds = true);
            tell(progress.done.load(Relaxed), progress.total.load(Relaxed));
            thread::sleep(Duration::from_millis(100));
        }
        copy.join()
    });
    with(|s| s.copying_sounds = false);
    matches!(kept, Ok(Ok(_))).then_some(())
}

/// The sound library release `version`, published as its own release (`sounds-<version>`, from
/// `.github/workflows/release.yml`): `index.json`, `CREDITS.txt` and the parts.
pub fn sounds_url(version: &str) -> String {
    format!("https://github.com/{REPO}/releases/download/sounds-{version}")
}

/// The sound library to download: the one this build ships with.
pub fn sounds_wanted() -> String {
    SHIPPED_RELEASE.trim().to_owned()
}

/// The sound library's state, in a line, and the word of the key that fetches it, where one shows: `Download` without one
/// (or with one cut short), `Update` with an older one; none while the installed one is the newest, or one is downloading.
pub fn sounds_line() -> (String, Option<&'static str>) {
    let status = status();
    let bundle = crate::content::factory().bundle.as_deref();
    let installed = bundle.map(|b| b.index.release.as_str());
    let newest = sounds_wanted();
    let key = match installed {
        None => Some("Download"),
        Some(v) if install::older(v, &newest) => Some("Update"),
        Some(_) if install::needed(bundle) => Some("Download"),
        Some(_) => None,
    };
    let mb = |bytes: u64| bytes.div_ceil(1_000_000);
    let line = match &status.sounds {
        Job::Running(..) if status.waiting_for_wifi => "Waiting for Wi-Fi".into(),
        Job::Running(done, total) if status.copying_sounds => {
            format!(
                "Copying the app's own sounds, {}",
                Job::percent(*done, *total)
            )
        }
        Job::Running(done, total) => {
            let percent = Job::percent(*done, *total);
            format!("Downloading {percent} ({} of {} MB)", mb(*done), mb(*total))
        }
        Job::Done(done) => done.clone(),
        Job::Failed(why) => format!("Could not download it. {why}"),
        Job::Idle => match installed {
            None => "Not installed, about 740 MB".into(),
            Some(v) if key.is_some() => format!("Version {v}, {newest} is out"),
            Some(v) => format!("Version {v}"),
        },
    };
    let idle = matches!(status.sounds, Job::Idle | Job::Failed(_));
    (line, key.filter(|_| idle && install::dir().is_some()))
}

/// Downloads the sound library ([`sounds_wanted`]) into its folder on a worker, unless it is running: only the parts
/// the folder lacks. On Android's full APK the folder first gets the APK's own sounds ([`keep_sounds`]), so that only
/// what changed downloads.
pub fn download_sounds() {
    let Some(target) = install::dir() else { return };
    if with(|s| std::mem::replace(&mut s.sounds, Job::Running(0, 0)).running()) {
        return;
    }
    let version = sounds_wanted();
    thread::spawn(move || {
        #[cfg(target_os = "android")]
        let _ = keep_sounds(|done, total| with(|s| s.sounds = Job::Running(done, total)));
        let progress = Progress::default();
        let tell = || {
            let (done, total) = (progress.done.load(Relaxed), progress.total.load(Relaxed));
            with(|s| s.sounds = Job::Running(done, total));
        };
        let fetch = |url: &str, to: &Path, grown: &dyn Fn(u64)| {
            network_allowed()?;
            get(url, to, &|n| {
                grown(n);
                tell();
            })
        };
        let result = install::download(&sounds_url(&version), &target, &progress, &fetch);
        with(|s| {
            s.waiting_for_wifi = false;
            s.sounds_ended = true;
            s.sounds = match result {
                Ok(_) => Job::Done(format!(
                    "Downloaded. Restart {} to use it.",
                    crate::APP_NAME
                )),
                Err(err) => Job::Failed(err.to_string()),
            };
        });
    });
}

/// How the sound library's download ended, once: `Err` with why it failed.
pub fn take_sounds_end() -> Option<Result<(), String>> {
    with(|s| {
        if !std::mem::take(&mut s.sounds_ended) {
            return None;
        }
        match &s.sounds {
            Job::Failed(why) => Some(Err(why.clone())),
            _ => Some(Ok(())),
        }
    })
}

/// Waits while the only network is metered and mobile data is not allowed (Android); fails without a network.
fn network_allowed() -> io::Result<()> {
    #[cfg(target_os = "android")]
    loop {
        use crate::android::Network;
        let wait = match crate::android::network() {
            Network::None => return Err(io::Error::other(OFFLINE)),
            Network::Metered => !MOBILE_DATA.load(Relaxed),
            Network::Unmetered => false,
        };
        with(|s| s.waiting_for_wifi = wait);
        if !wait {
            return Ok(());
        }
        thread::sleep(Duration::from_secs(5));
    }
    #[cfg(not(target_os = "android"))]
    Ok(())
}

/// Downloads `url` into `to`, going on from the bytes `to` holds, telling `grown` its size as it grows. A failure is
/// tried again after [`RETRIES`], but without a network or a file there. Blocks: call it on a worker.
pub fn get(url: &str, to: &Path, grown: &dyn Fn(u64)) -> io::Result<()> {
    let mut waits = RETRIES.into_iter();
    loop {
        let err = match transfer(url, to, grown) {
            Ok(()) => return Ok(()),
            Err(err) => err,
        };
        let hopeless = err.kind() == io::ErrorKind::NotFound || err.to_string() == OFFLINE;
        match waits.next().filter(|_| !hopeless) {
            Some(secs) => thread::sleep(Duration::from_secs(secs)),
            None => return Err(err),
        }
    }
}

/// The size of the file at `path`, 0 without one.
fn size_of(path: &Path) -> u64 {
    fs::metadata(path).map_or(0, |m| m.len())
}

/// One try of [`get`]: `curl`, its exit code read as the error.
#[cfg(not(target_os = "android"))]
fn transfer(url: &str, to: &Path, grown: &dyn Fn(u64)) -> io::Result<()> {
    use std::io::Read;
    use std::process::{Command, Stdio};
    let mut curl = Command::new("curl");
    // Only HTTPS, redirects too; a stalled transfer (under 1 KB/s for a minute) fails and is tried again.
    curl.args(["--fail", "--silent", "--show-error", "--location"])
        .args(["--proto", "=https", "--proto-redir", "=https"])
        .args([
            "--connect-timeout",
            "30",
            "--speed-limit",
            "1024",
            "--speed-time",
            "60",
        ])
        .args(["--continue-at", "-", "--output"])
        .arg(to)
        .arg(url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    // No console window flashing up for it.
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut curl, 0x0800_0000);
    let mut child = curl.spawn().map_err(|err| match err.kind() {
        io::ErrorKind::NotFound => io::Error::other("Downloads need curl, which is not installed."),
        _ => err,
    })?;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        grown(size_of(to));
        thread::sleep(Duration::from_millis(100));
    };
    grown(size_of(to));
    let mut why = String::new();
    if let Some(mut stderr) = child.stderr.take() {
        let _ = stderr.read_to_string(&mut why);
    }
    let why = why.trim().trim_start_matches("curl: ").to_owned();
    match status.code() {
        Some(0) => Ok(()),
        // Could not resolve the host, or connect to it.
        Some(6 | 7) => Err(io::Error::other(OFFLINE)),
        Some(22) if why.contains("404") => Err(io::Error::new(io::ErrorKind::NotFound, why)),
        _ => Err(io::Error::other(why)),
    }
}

/// One try of [`get`]: `HoneydewActivity.download`, on a thread of its own while this one tells the size.
#[cfg(target_os = "android")]
fn transfer(url: &str, to: &Path, grown: &dyn Fn(u64)) -> io::Result<()> {
    let (url, path) = (url.to_owned(), to.to_string_lossy().into_owned());
    let worker = thread::spawn(move || crate::android::download(&url, &path));
    while !worker.is_finished() {
        grown(size_of(to));
        thread::sleep(Duration::from_millis(100));
    }
    grown(size_of(to));
    let failed = worker
        .join()
        .map_err(|_| io::Error::other("The download stopped."))?;
    match failed.as_deref() {
        None => Ok(()),
        Some("offline") => Err(io::Error::other(OFFLINE)),
        Some(why) if why.contains("404") => Err(io::Error::new(io::ErrorKind::NotFound, why)),
        Some(why) => Err(io::Error::other(why.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sound_library_line_says_how_the_download_gets_on() {
        let line = |sounds: Job, waiting_for_wifi| {
            with(|s| (s.sounds, s.waiting_for_wifi) = (sounds, waiting_for_wifi));
            sounds_line()
        };
        let running = || Job::Running(74_000_000, 740_000_000);
        let (text, key) = line(running(), false);
        assert_eq!(
            (text.as_str(), key),
            ("Downloading 10% (74 of 740 MB)", None)
        );
        assert_eq!(line(running(), true).0, "Waiting for Wi-Fi");
        let failed = line(Job::Failed(OFFLINE.into()), false).0;
        assert_eq!(failed, format!("Could not download it. {OFFLINE}"));
        line(Job::Idle, false);
    }
}
