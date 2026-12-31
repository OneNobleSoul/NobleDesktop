//! The media player Windows shows in its volume flyout: what is playing, and its keys.

use crate::Result;
use serde::{Deserialize, Serialize};

/// Mirror of `MediaState` in `types.ts`.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaState {
    /// False when no program plays or offers media.
    pub available: bool,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub app: String,
    pub playing: bool,
    pub position_ms: u64,
    /// 0 for live streams and players that do not tell.
    pub duration_ms: u64,
    /// Cover as data URL, empty when there is none.
    pub art: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaAction {
    PlayPause,
    Next,
    Previous,
}

/// What is playing now. Nothing playing gives an empty state, not an error.
/// Waits for the player and can take a moment, so call it from a background thread.
///
/// `known` is an earlier state. Its cover is used again for the same track, because reading
/// one can move megabytes.
pub fn state(known: Option<&MediaState>) -> Result<MediaState> {
    imp::state(known)
}

/// Sends a media key to the current player.
pub fn control(action: MediaAction) -> Result<()> {
    imp::control(action)
}

/// Jumps to a position in the current title. Not every player allows it.
pub fn seek(position_ms: i64) -> Result<()> {
    imp::seek(position_ms)
}

#[cfg(any(windows, test))]
const TICKS_PER_MS: i64 = 10_000;

/// Position data of a player in ticks of 100 ns, as Windows reports it.
#[cfg(any(windows, test))]
#[derive(Debug, Clone, Copy, Default)]
struct Timeline {
    start: i64,
    end: i64,
    position: i64,
    /// Time of `position`, 0 when the player does not set it.
    updated: i64,
    /// Playback speed, 0 while paused.
    rate: f64,
}

#[cfg(any(windows, test))]
impl Timeline {
    /// Position and duration in milliseconds. Many players report the position only
    /// every few seconds, so the time since then is added.
    fn at(self, now: i64) -> (u64, u64) {
        let duration = self.duration();
        let elapsed = if self.updated > 0 {
            now.saturating_sub(self.updated).max(0) as f64 * self.rate
        } else {
            0.0
        };
        let position = self.position.saturating_sub(self.start).saturating_add(elapsed as i64).max(0);
        let position = if duration > 0 { position.min(duration) } else { position };
        ((position / TICKS_PER_MS) as u64, (duration / TICKS_PER_MS) as u64)
    }

    /// The time a player expects for a position in milliseconds, inside of the title.
    fn seek_to(self, position_ms: i64) -> i64 {
        let ticks = position_ms.max(0).saturating_mul(TICKS_PER_MS).min(self.duration());
        self.start.saturating_add(ticks)
    }

    fn duration(self) -> i64 {
        self.end.saturating_sub(self.start).max(0)
    }
}

/// Type of an image by its first bytes. What the player claims is not used.
#[cfg(any(windows, test))]
fn image_type(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
        [b'G', b'I', b'F', b'8', ..] => Some("image/gif"),
        [b'B', b'M', ..] => Some("image/bmp"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        _ => None,
    }
}

#[cfg(windows)]
pub(crate) use imp::{read_image, wait, wait_for};

#[cfg(windows)]
mod imp {
    use super::{image_type, MediaAction, MediaState, Timeline};
    use crate::audio::ComGuard;
    use crate::folders::take_task_string;
    use crate::processes::display_text;
    use crate::{Result, WinError};
    use base64::{engine::general_purpose::STANDARD, Engine};
    use std::sync::mpsc;
    use std::time::Duration;
    use windows::core::{RuntimeType, HSTRING};
    use windows::Media::Control::{
        GlobalSystemMediaTransportControlsSession as Player, GlobalSystemMediaTransportControlsSessionManager as Manager,
        GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
    };
    use windows::Storage::Streams::{DataReader, IRandomAccessStreamReference};
    use windows::Win32::Foundation::{ERROR_TIMEOUT, REGDB_E_CLASSNOTREG};
    use windows::Win32::System::Com::COINIT_MULTITHREADED;
    use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
    use windows::Win32::UI::Shell::{IShellItem, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY};
    use windows_future::{AsyncOperationCompletedHandler, IAsyncOperation};

    /// A player that hangs must not block us forever.
    const TIMEOUT: Duration = Duration::from_secs(2);
    const MAX_IMAGE_BYTES: u64 = 2 * 1024 * 1024;

    pub fn state(known: Option<&MediaState>) -> Result<MediaState> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        match current_player()? {
            Some(player) => describe(&player, known).map_err(WinError::api("reading the media player")),
            None => Ok(MediaState::default()),
        }
    }

    pub fn control(action: MediaAction) -> Result<()> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        let player = active_player()?;
        send(match action {
            MediaAction::PlayPause => player.TryTogglePlayPauseAsync(),
            MediaAction::Next => player.TrySkipNextAsync(),
            MediaAction::Previous => player.TrySkipPreviousAsync(),
        })
    }

    pub fn seek(position_ms: i64) -> Result<()> {
        let _com = ComGuard::new(COINIT_MULTITHREADED)?;
        let player = active_player()?;
        let timeline = timeline(&player, 0.0).map_err(WinError::api("reading the media player"))?;
        // A live stream has no length and no position to go to.
        if timeline.duration() == 0 {
            return Err(not_supported());
        }
        send(player.TryChangePlaybackPositionAsync(timeline.seek_to(position_ms)))
    }

    fn active_player() -> Result<Player> {
        current_player()?.ok_or_else(|| WinError::Invalid("nothing is playing".into()))
    }

    /// Waits for the answer of the player to a command.
    fn send(command: windows::core::Result<IAsyncOperation<bool>>) -> Result<()> {
        match command.and_then(wait).map_err(WinError::api("controlling the media player"))? {
            true => Ok(()),
            false => Err(not_supported()),
        }
    }

    fn not_supported() -> WinError {
        WinError::Invalid("the media player does not support this".into())
    }

    /// `None` when nothing plays, or on Windows editions without the media features.
    fn current_player() -> Result<Option<Player>> {
        match Manager::RequestAsync().and_then(wait) {
            // Windows returns no object when there is no player, which arrives as an error.
            Ok(manager) => Ok(manager.GetCurrentSession().ok()),
            Err(e) if e.code() == REGDB_E_CLASSNOTREG => Ok(None),
            Err(e) => Err(WinError::api("finding the media player")(e)),
        }
    }

    fn describe(player: &Player, known: Option<&MediaState>) -> windows::core::Result<MediaState> {
        let properties = wait(player.TryGetMediaPropertiesAsync()?)?;
        let playback = player.GetPlaybackInfo()?;
        let playing = playback.PlaybackStatus()? == Status::Playing;
        // Players that do not set a rate play at normal speed.
        let rate = playback.PlaybackRate().and_then(|rate| rate.Value()).unwrap_or(1.0);
        let (position_ms, duration_ms) = timeline(player, if playing { rate } else { 0.0 }).unwrap_or_default().at(now());
        let text = |value: windows::core::Result<HSTRING>| value.map(|text| display_text(&text.to_string())).unwrap_or_default();
        let mut state = MediaState {
            available: true,
            title: text(properties.Title()),
            artist: text(properties.Artist()),
            album: text(properties.AlbumTitle()),
            app: player
                .SourceAppUserModelId()
                .map(|id| app_name(&id.to_string()))
                .unwrap_or_default(),
            playing,
            position_ms,
            duration_ms,
            art: String::new(),
        };
        let track = |s: &MediaState| (s.title.clone(), s.artist.clone(), s.album.clone(), s.app.clone());
        state.art = match known.filter(|k| !k.art.is_empty() && track(k) == track(&state)) {
            Some(known) => known.art.clone(),
            None => properties.Thumbnail().ok().and_then(|art| read_image(&art)).unwrap_or_default(),
        };
        Ok(state)
    }

    fn timeline(player: &Player, rate: f64) -> windows::core::Result<Timeline> {
        let timeline = player.GetTimelineProperties()?;
        Ok(Timeline {
            start: timeline.StartTime()?.Duration,
            end: timeline.EndTime()?.Duration,
            position: timeline.Position()?.Duration,
            updated: timeline.LastUpdatedTime()?.UniversalTime,
            rate,
        })
    }

    /// Current time in the unit of `Timeline::updated`.
    fn now() -> i64 {
        // SAFETY: no arguments.
        let time = unsafe { GetSystemTimeAsFileTime() };
        i64::from(time.dwHighDateTime) << 32 | i64::from(time.dwLowDateTime)
    }

    /// Name from the start menu for the id of an app, or the id itself.
    fn app_name(id: &str) -> String {
        let is_plain = id.chars().all(|c| c.is_alphanumeric() || " ._-!{}()".contains(c));
        let name = if is_plain { start_menu_name(id) } else { None };
        display_text(&name.unwrap_or_else(|| id.to_owned()))
    }

    fn start_menu_name(id: &str) -> Option<String> {
        let path = HSTRING::from(format!("shell:AppsFolder\\{id}"));
        // SAFETY: COM is initialised, `path` outlives the call and the returned string is ours.
        unsafe {
            let item: IShellItem = SHCreateItemFromParsingName(&path, None).ok()?;
            Some(
                take_task_string(item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?)
                    .to_string_lossy()
                    .into_owned(),
            )
        }
    }

    /// Loads a picture another program provides, as data URL.
    pub(crate) fn read_image(picture: &IRandomAccessStreamReference) -> Option<String> {
        let stream = wait(picture.OpenReadAsync().ok()?).ok()?;
        let size = stream.Size().ok().filter(|size| (1..=MAX_IMAGE_BYTES).contains(size))? as u32;
        let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0).ok()?).ok()?;
        let loaded = wait(reader.LoadAsync(size).ok()?).ok()?;
        let mut image = vec![0; loaded.min(size) as usize];
        reader.ReadBytes(&mut image).ok()?;
        data_url(&image)
    }

    pub fn data_url(image: &[u8]) -> Option<String> {
        Some(format!("data:{};base64,{}", image_type(image)?, STANDARD.encode(image)))
    }

    /// Waits for a WinRT call, but not longer than [`TIMEOUT`].
    pub(crate) fn wait<T: RuntimeType + 'static>(operation: IAsyncOperation<T>) -> windows::core::Result<T> {
        wait_for(TIMEOUT, operation)
    }

    pub(crate) fn wait_for<T: RuntimeType + 'static>(limit: Duration, operation: IAsyncOperation<T>) -> windows::core::Result<T> {
        let (done, finished) = mpsc::channel();
        operation.SetCompleted(&AsyncOperationCompletedHandler::new(move |_, _| {
            // Nobody listens any more after a timeout.
            let _ = done.send(());
            Ok(())
        }))?;
        if finished.recv_timeout(limit).is_err() {
            let _ = operation.Cancel();
            return Err(ERROR_TIMEOUT.into());
        }
        operation.GetResults()
    }
}

#[cfg(not(windows))]
mod imp {
    use super::{MediaAction, MediaState};
    use crate::{Result, WinError};

    pub fn state(_: Option<&MediaState>) -> Result<MediaState> {
        Ok(MediaState::default())
    }

    pub fn control(_action: MediaAction) -> Result<()> {
        Err(WinError::Unsupported)
    }

    pub fn seek(_position_ms: i64) -> Result<()> {
        Err(WinError::Unsupported)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECOND: i64 = 10_000_000;

    #[test]
    fn position_moves_while_playing() {
        let playing = Timeline {
            start: 0,
            end: 200 * SECOND,
            position: 10 * SECOND,
            updated: 1000 * SECOND,
            rate: 1.0,
        };
        assert_eq!(playing.at(1005 * SECOND), (15_000, 200_000));
        assert_eq!(Timeline { rate: 0.0, ..playing }.at(1005 * SECOND), (10_000, 200_000));
        assert_eq!(Timeline { rate: 2.0, ..playing }.at(1005 * SECOND), (20_000, 200_000));
        assert_eq!(playing.at(9999 * SECOND), (200_000, 200_000));
        assert_eq!(playing.at(0), (10_000, 200_000));
    }

    #[test]
    fn seeking_stays_inside_of_the_title() {
        let part = Timeline {
            start: 60 * SECOND,
            end: 90 * SECOND,
            ..Default::default()
        };
        assert_eq!(part.seek_to(10_000), 70 * SECOND);
        assert_eq!(part.seek_to(-5), 60 * SECOND);
        assert_eq!(part.seek_to(i64::MAX), 90 * SECOND);
    }

    #[test]
    fn odd_timelines_do_no_harm() {
        assert_eq!(Timeline::default().at(SECOND), (0, 0));
        assert_eq!(
            Timeline {
                position: 5 * SECOND,
                ..Default::default()
            }
            .at(SECOND),
            (5_000, 0)
        );
        assert_eq!(
            Timeline {
                start: SECOND,
                end: 0,
                position: -SECOND,
                updated: 0,
                rate: 1.0
            }
            .at(0),
            (0, 0)
        );
        assert_eq!(
            Timeline {
                start: i64::MIN,
                end: i64::MAX,
                rate: f64::NAN,
                updated: 1,
                position: 0
            }
            .at(2)
            .1,
            (i64::MAX / 10_000) as u64
        );
        let offset = Timeline {
            start: 60 * SECOND,
            end: 90 * SECOND,
            position: 70 * SECOND,
            ..Default::default()
        };
        assert_eq!(offset.at(0), (10_000, 30_000));
    }

    #[test]
    fn art_needs_a_known_image_type() {
        assert_eq!(image_type(b"\x89PNG"), Some("image/png"));
        assert_eq!(image_type(b"\xFF\xD8\xFF\xE0"), Some("image/jpeg"));
        assert_eq!(image_type(b"RIFF0000WEBPVP8 "), Some("image/webp"));
        assert_eq!(image_type(b"<svg onload=alert(1)>"), None);
        assert_eq!(image_type(b""), None);
    }

    #[test]
    fn json_matches_the_ui() {
        assert_eq!(
            serde_json::to_value(MediaState::default()).unwrap(),
            serde_json::json!({
                "available": false, "title": "", "artist": "", "album": "", "app": "",
                "playing": false, "positionMs": 0, "durationMs": 0, "art": "",
            })
        );
        assert_eq!(
            serde_json::from_str::<MediaAction>(r#""playPause""#).unwrap(),
            MediaAction::PlayPause
        );
        assert!(serde_json::from_str::<MediaAction>(r#""stop""#).is_err());
    }

    #[cfg(windows)]
    #[test]
    fn art_becomes_a_data_url() {
        assert_eq!(imp::data_url(b"\x89PNG").as_deref(), Some("data:image/png;base64,iVBORw=="));
        assert_eq!(imp::data_url(b"text"), None);
    }

    #[cfg(windows)]
    #[test]
    fn state_works_without_a_player() {
        let state = state(None).unwrap();
        assert!(state.available || state == MediaState::default());
    }
}
