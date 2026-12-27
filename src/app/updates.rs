//! The sound library's download in the app (#66, [`crate::update`]). At start on Android, where one is to be fetched (the
//! base APK; the desktop's is `app/sounds.rs`'s); then a message says how it ended, unless one is open.

use super::HoneydewApp;
use crate::content::install;
use crate::ui::views::{Nav, Overlay};
use crate::update;

/// The message of the sound library's download's end.
const SOUNDS_TAG: &str = "update_sounds";

impl HoneydewApp {
    pub(super) fn updates_at_start(&mut self) {
        update::allow_mobile_data(self.settings.sounds_mobile_data);
        if cfg!(target_os = "android") && install::needed(self.files.factory.bundle.as_deref()) {
            self.download_sounds();
        }
    }

    /// Downloads the sound library, with a flash that says where to follow it.
    pub(super) fn download_sounds(&mut self) {
        update::download_sounds();
        (self.files)
            .flash("Downloading the sound library...\nMain menu > SETTINGS > Sound library shows how far it is.");
    }

    pub(super) fn updates(&mut self) {
        update::allow_mobile_data(self.settings.sounds_mobile_data);
        let message = |o: &Overlay| matches!(o, Overlay::Message { .. });
        if self.nav.overlays.iter().any(message) {
            return;
        }
        let missing = self.files.factory.bundle.is_none();
        let lines = match update::take_sounds_end() {
            Some(Ok(())) => vec![
                "The sound library is downloaded.".into(),
                format!("Restart {} to use it.", crate::APP_NAME),
            ],
            // An update of the library fails quietly (SETTINGS tells why); without one, the user is told.
            Some(Err(why)) if missing => {
                vec!["The sound library could not be downloaded.".into(), why]
            }
            _ => return,
        };
        let (tag, confirm, extra) = (SOUNDS_TAG, None, None);
        self.navigate(Nav::Open(Overlay::Message {
            tag,
            lines,
            confirm,
            extra,
        }));
    }
}
