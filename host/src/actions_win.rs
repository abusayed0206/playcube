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
    let mut pos = tl.Position()?.Duration; // 100 ns ticks
    // Apps only report position now and then; while playing, add the time since that report.
    if session.GetPlaybackInfo()?.PlaybackStatus()? == Status::Playing {
        let ft = unsafe { GetSystemTimeAsFileTime() };
        let now = ((ft.dwHighDateTime as i64) << 32) | ft.dwLowDateTime as i64;
        pos += (now - tl.LastUpdatedTime()?.UniversalTime).max(0);
    }
    let (min, max) = (tl.MinSeekTime()?.Duration, tl.MaxSeekTime()?.Duration);
    let mut target = (pos + delta_s * 10_000_000).max(min);
    if max > min {
        target = target.min(max);
    }
    session.TryChangePlaybackPositionAsync(target)?.get()?;
    Ok(())
}
