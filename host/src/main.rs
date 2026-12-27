//! PlayCube host: tray icon + runs actions the cube can't send as keys.
#![windows_subsystem = "windows"]

mod actions_win;
mod link;

use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::mpsc;
use std::time::Duration;

use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIconBuilder};
use windows::Win32::System::WinRT::{RoInitialize, RO_INIT_MULTITHREADED};
use windows::Win32::UI::WindowsAndMessaging::{DispatchMessageW, PeekMessageW, TranslateMessage, MSG, PM_REMOVE};

const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn main() {
    let status = link::Shared::default();
    let (tx, rx) = mpsc::channel();

    // WinRT media calls need an initialised apartment, so all actions run on this one thread.
    std::thread::spawn(move || {
        unsafe {
            let _ = RoInitialize(RO_INIT_MULTITHREADED);
        }
        for (a, arg) in rx {
            actions_win::run(a, arg);
        }
    });
    {
        let (tx, st) = (tx.clone(), status.clone());
        std::thread::spawn(move || link::serial_loop(tx, st));
    }
    {
        let st = status.clone();
        std::thread::spawn(move || {
            tokio::runtime::Runtime::new().expect("tokio").block_on(link::ble_loop(tx, st));
        });
    }

    let status_item = MenuItem::new("Starting…", false, None);
    let battery_item = MenuItem::new("Battery: –", false, None);
    let autostart = CheckMenuItem::new("Start with Windows", true, autostart_enabled(), None);
    let quit = MenuItem::new("Quit", true, None);
    let menu = Menu::new();
    menu.append_items(&[&status_item, &battery_item, &PredefinedMenuItem::separator(), &autostart, &quit])
        .expect("menu");
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("PlayCube")
        .with_icon(icon())
        .build()
        .expect("tray icon");

    let mut last_battery = String::new();
    loop {
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == quit.id() {
                return;
            }
            if ev.id == autostart.id() {
                set_autostart(autostart.is_checked());
            }
        }
        let s = status.lock().unwrap().clone();
        status_item.set_text(if s.usb { "USB: connected".to_string() } else { s.ble });
        let battery = match s.battery {
            Some(b) => format!("Battery: {b}%"),
            None => "Battery: –".into(),
        };
        if battery != last_battery {
            battery_item.set_text(&battery);
            // Hovering the tray icon shows the level without opening the menu.
            let _ = tray.set_tooltip(Some(format!("PlayCube · {battery}")));
            last_battery = battery;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn reg(args: &[&str]) -> bool {
    Command::new("reg").args(args).creation_flags(CREATE_NO_WINDOW).status().is_ok_and(|s| s.success())
}

fn autostart_enabled() -> bool {
    reg(&["query", RUN_KEY, "/v", "PlayCube"])
}

fn set_autostart(on: bool) {
    if on {
        let exe = std::env::current_exe().unwrap_or_default();
        let quoted = format!("\"{}\"", exe.display());
        reg(&["add", RUN_KEY, "/v", "PlayCube", "/t", "REG_SZ", "/d", &quoted, "/f"]);
    } else {
        reg(&["delete", RUN_KEY, "/v", "PlayCube", "/f"]);
    }
}

/// 16x16 rounded square, drawn in code so there is no asset file.
fn icon() -> Icon {
    let mut rgba = Vec::with_capacity(16 * 16 * 4);
    for y in 0..16i32 {
        for x in 0..16i32 {
            let corner = (x < 2 || x > 13) && (y < 2 || y > 13);
            let center = (6..10).contains(&x) && (6..10).contains(&y);
            let px: [u8; 4] = if corner { [0, 0, 0, 0] } else if center { [255, 255, 255, 255] } else { [40, 120, 220, 255] };
            rgba.extend_from_slice(&px);
        }
    }
    Icon::from_rgba(rgba, 16, 16).expect("icon")
}
