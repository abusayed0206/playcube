//! Actions the cube can't do as HID keys: seek, lock, shutdown/restart/hibernate.
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use protocol::Action;
use windows::core::{w, HSTRING};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager as Manager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as Status,
};
use windows::Win32::System::Shutdown::LockWorkStation;
use windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime;
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, IDCANCEL, IDOK, MB_ICONWARNING, MB_OKCANCEL, MB_SETFOREGROUND, MB_TOPMOST};

/// A power action is already waiting for confirmation: ignore repeats from the cube.
static PENDING: AtomicBool = AtomicBool::new(false);

pub fn run(a: Action, secs: u8) {
    let secs = secs as i64;
    let r = match a {
        Action::SeekBack => seek(-secs),
        Action::SeekFwd => seek(secs),
        Action::Lock => unsafe { LockWorkStation() },
        Action::Shutdown => {
            power("Shutting down in 10 s.\nPress Cancel to stop.", &["/s", "/t", "10"], true);
            Ok(())
        }
        Action::Restart => {
            power("Restarting in 10 s.\nPress Cancel to stop.", &["/r", "/t", "10"], true);
            Ok(())
        }
        Action::Hibernate => {
            // shutdown /h can't be delayed, so ask first instead.
            power("Hibernate now?", &["/h"], false);
            Ok(())
        }
        _ => Ok(()),
    };
    if let Err(e) = r {
        eprintln!("{a:?} failed: {e}");
    }
}

/// `scheduled`: start the timed shutdown now, Cancel aborts it. Otherwise OK runs it.
fn power(text: &'static str, args: &'static [&'static str], scheduled: bool) {
    if PENDING.swap(true, Ordering::SeqCst) {
        return;
    }
    if scheduled {
        shutdown(&[args, &["/c", "PlayCube"]].concat());
    }
    std::thread::spawn(move || {
        let flags = MB_OKCANCEL | MB_ICONWARNING | MB_TOPMOST | MB_SETFOREGROUND;
        let choice = unsafe { MessageBoxW(None, &HSTRING::from(text), w!("PlayCube"), flags) };
        if scheduled && choice == IDCANCEL {
            shutdown(&["/a"]);
        } else if !scheduled && choice == IDOK {
            shutdown(args);
        }
        PENDING.store(false, Ordering::SeqCst);
    });
}

fn shutdown(args: &[&str]) {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000; // no console flash from a GUI app
    let _ = Command::new("shutdown").args(args).creation_flags(CREATE_NO_WINDOW).status();
}

fn seek(delta_s: i64) -> windows::core::Result<()> {
    let session = Manager::RequestAsync()?.get()?.GetCurrentSession()?;
    let tl = session.GetTimelineProperties()?;
    let playing = session.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing;
    let ft = unsafe { GetSystemTimeAsFileTime() };
    let now = ((ft.dwHighDateTime as i64) << 32) | ft.dwLowDateTime as i64;
    let target = seek_target(
        tl.Position()?.Duration,
        tl.LastUpdatedTime()?.UniversalTime,
        now,
        playing,
        delta_s,
        tl.MinSeekTime()?.Duration,
        tl.MaxSeekTime()?.Duration,
    );
    session.TryChangePlaybackPositionAsync(target)?.get()?;
    Ok(())
}

/// All times in 100 ns ticks. Apps only report position now and then, so while playing
/// add the time since that report. Clamped to the seekable range when the app gives one.
fn seek_target(pos: i64, updated: i64, now: i64, playing: bool, delta_s: i64, min: i64, max: i64) -> i64 {
    let pos = if playing { pos + (now - updated).max(0) } else { pos };
    let target = (pos + delta_s * 10_000_000).max(min);
    if max > min {
        target.min(max)
    } else {
        target
    }
}

#[cfg(test)]
mod tests {
    use super::seek_target;
    const S: i64 = 10_000_000;

    #[test]
    fn paused_seek_moves_from_reported_position() {
        assert_eq!(seek_target(60 * S, 0, 999 * S, false, 10, 0, 300 * S), 70 * S);
        assert_eq!(seek_target(60 * S, 0, 999 * S, false, -10, 0, 300 * S), 50 * S);
    }

    #[test]
    fn playing_adds_time_since_last_report() {
        // reported 60 s, 5 s ago -> really at 65 s, +10 -> 75 s
        assert_eq!(seek_target(60 * S, 100 * S, 105 * S, true, 10, 0, 300 * S), 75 * S);
        // clock skew (report "in the future") never moves backwards
        assert_eq!(seek_target(60 * S, 105 * S, 100 * S, true, 10, 0, 300 * S), 70 * S);
    }

    #[test]
    fn clamps_to_seekable_range() {
        assert_eq!(seek_target(5 * S, 0, 0, false, -10, 0, 300 * S), 0);
        assert_eq!(seek_target(295 * S, 0, 0, false, 10, 0, 300 * S), 300 * S);
        // live streams report max == min: only the lower clamp applies
        assert_eq!(seek_target(50 * S, 0, 0, false, 10, 0, 0), 60 * S);
    }
}
