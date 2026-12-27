//! Shared between firmware, host app and (by byte layout) the config PWA.
//! Wire formats are plain fixed-size bytes so the JS config page needs no decoder.
#![no_std]

/// Custom GATT service (event + config). Keep in sync with config-app/index.html.
pub const SERVICE_UUID: &str = "6e3c0001-8b2f-4c1a-9b7e-3d5a1c2f0b10";
pub const EVENT_UUID: &str = "6e3c0002-8b2f-4c1a-9b7e-3d5a1c2f0b10";
pub const CONFIG_UUID: &str = "6e3c0003-8b2f-4c1a-9b7e-3d5a1c2f0b10";
/// USB CDC frame: [SERIAL_MAGIC, action, arg], or [SERIAL_MAGIC, SERIAL_BATTERY, percent].
pub const SERIAL_MAGIC: u8 = 0xA5;
/// Not an action id: marks a battery report in a serial frame.
pub const SERIAL_BATTERY: u8 = 0xFE;
/// Wired mode USB IDs (Espressif VID, test PID). Host app finds the serial port by these.
pub const USB_VID: u16 = 0x303A;
pub const USB_PID: u16 = 0x4001;

/// HID report map shared by BLE (cube) and USB (cube wired mode + dongle).
/// Report 1: consumer control (one 16-bit usage). Report 2: system control (power/sleep/wake bits).
pub const HID_REPORT_DESC: [u8; 52] = [
    0x05, 0x0C, 0x09, 0x01, 0xA1, 0x01, 0x85, 0x01, 0x15, 0x00, 0x26, 0xFF, 0x03, 0x19, 0x00, 0x2A, 0xFF,
    0x03, 0x75, 0x10, 0x95, 0x01, 0x81, 0x00, 0xC0, //
    0x05, 0x01, 0x09, 0x80, 0xA1, 0x01, 0x85, 0x02, 0x19, 0x81, 0x29, 0x83, 0x15, 0x00, 0x25, 0x01, 0x75,
    0x01, 0x95, 0x03, 0x81, 0x02, 0x95, 0x05, 0x81, 0x01, 0xC0,
];

/// ESP-NOW frames between cube and USB dongle: [NOW_MAGIC, kind, ..].
pub const NOW_MAGIC: u8 = 0xC0;
/// cube -> dongle: [MAGIC, ACTION, action, seek_secs]
pub const NOW_ACTION: u8 = 0;
/// cube -> dongle: [MAGIC, PAIR_REQ] in answer to an offer
pub const NOW_PAIR_REQ: u8 = 1;
/// dongle -> cube: [MAGIC, PAIR_ACK]
pub const NOW_PAIR_ACK: u8 = 2;
/// dongle -> broadcast while in pairing mode: [MAGIC, OFFER]
pub const NOW_OFFER: u8 = 3;
/// cube -> dongle: [MAGIC, BATTERY, percent]
pub const NOW_BATTERY: u8 = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Action {
    None = 0,
    PlayPause,
    Next,
    Prev,
    Stop,
    Mute,
    VolUp,
    VolDown,
    SeekBack,
    SeekFwd,
    Sleep,
    Lock,
    Shutdown,
    Restart,
    Hibernate,
    CubeOff,
    Battery,
}

impl Action {
    pub fn from_u8(v: u8) -> Option<Self> {
        use Action::*;
        const ALL: [Action; 17] = [
            None, PlayPause, Next, Prev, Stop, Mute, VolUp, VolDown, SeekBack, SeekFwd, Sleep, Lock,
            Shutdown, Restart, Hibernate, CubeOff, Battery,
        ];
        ALL.get(v as usize).copied()
    }

    /// HID Consumer Page usage, sent straight to the OS (no host app needed).
    pub fn consumer_usage(self) -> Option<u16> {
        Some(match self {
            Action::PlayPause => 0xCD,
            Action::Next => 0xB5,
            Action::Prev => 0xB6,
            Action::Stop => 0xB7,
            Action::Mute => 0xE2,
            Action::VolUp => 0xE9,
            Action::VolDown => 0xEA,
            _ => return None,
        })
    }

    /// Bit in the HID System Control report (Generic Desktop 0x81..). Works without host app.
    pub fn system_bit(self) -> Option<u8> {
        match self {
            Action::Sleep => Some(1 << 1), // 0x82 System Sleep
            _ => None,
        }
    }

    /// Needs the PC host app (sent as an event, not a key).
    pub fn needs_host(self) -> bool {
        matches!(
            self,
            Action::SeekBack | Action::SeekFwd | Action::Lock | Action::Shutdown | Action::Restart | Action::Hibernate
        )
    }

    /// Repeats while the button is held.
    pub fn repeats(self) -> bool {
        matches!(self, Action::VolUp | Action::VolDown | Action::SeekBack | Action::SeekFwd)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Button {
    Center = 0,
    Up,
    Down,
    Left,
    Right,
}
pub const BUTTONS: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gesture {
    Tap = 0,
    Double = 1,
    Hold = 2,
}

/// Two-key chords: (a, b, hold time). Held together they fire `Config::combos[i]`
/// and the keys' own gestures are skipped.
pub const COMBOS: [(Button, Button, u32); 2] = [(Button::Up, Button::Down, 1000), (Button::Left, Button::Right, 2000)];

/// Config bytes: [VERSION, map[5][3] (tap,double,hold), combos[2], seek_secs, idle_secs].
pub const CONFIG_LEN: usize = 20;
pub const CONFIG_VERSION: u8 = 2;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Config {
    pub map: [[Action; 3]; BUTTONS],
    /// Up+Down held 1 s, Left+Right held 2 s.
    pub combos: [Action; 2],
    pub seek_secs: u8,
    /// Deep sleep after this many idle seconds (0 = never). Any key wakes it and is sent.
    pub idle_secs: u8,
}

impl Default for Config {
    fn default() -> Self {
        Config::DEFAULT
    }
}

impl Config {
    /// const so firmware can put it in a static.
    pub const DEFAULT: Config = {
        use Action::*;
        Config {
            map: [
                [PlayPause, Mute, CubeOff], // Center: hold 3 s = off; hold 1 s while off = on
                [VolUp, None, VolUp],       // Up
                [VolDown, None, VolDown],   // Down
                [Prev, None, SeekBack],     // Left
                [Next, None, SeekFwd],      // Right
            ],
            combos: [Battery, Shutdown],
            seek_secs: 10,
            // ~1 min keeps a 400 mAh cell going 3-6 weeks; reconnect after it is ~0.5-1.5 s.
            idle_secs: 60,
        }
    };

    pub fn action(&self, b: Button, g: Gesture) -> Action {
        self.map[b as usize][g as usize]
    }

    pub fn to_bytes(&self) -> [u8; CONFIG_LEN] {
        let mut out = [0u8; CONFIG_LEN];
        out[0] = CONFIG_VERSION;
        for (i, a) in self.map.iter().flatten().enumerate() {
            out[1 + i] = *a as u8;
        }
        out[16] = self.combos[0] as u8;
        out[17] = self.combos[1] as u8;
        out[18] = self.seek_secs;
        out[19] = self.idle_secs;
        out
    }

    /// Rejects wrong length/version and unknown actions (input comes from BLE/flash).
    pub fn from_bytes(b: &[u8]) -> Option<Self> {
        if b.len() != CONFIG_LEN || b[0] != CONFIG_VERSION {
            return None;
        }
        let mut cfg = Config::default();
        for (i, slot) in cfg.map.iter_mut().flatten().enumerate() {
            *slot = Action::from_u8(b[1 + i])?;
        }
        cfg.combos = [Action::from_u8(b[16])?, Action::from_u8(b[17])?];
        cfg.seek_secs = b[18].clamp(1, 120);
        // 0 = never; otherwise at least 10 s so the cube isn't asleep between presses.
        cfg.idle_secs = if b[19] == 0 { 0 } else { b[19].max(10) };
        // The cube must always be able to turn off: keep Center hold = CubeOff.
        cfg.map[Button::Center as usize][Gesture::Hold as usize] = Action::CubeOff;
        Some(cfg)
    }
}

pub const DEBOUNCE_MS: u32 = 20;
pub const HOLD_MS: u32 = 600;
/// Hold time for the CubeOff action (center key).
pub const OFF_HOLD_MS: u32 = 3000;
/// While off, the center key must be held this long to turn the cube on.
pub const ON_HOLD_MS: u32 = 1000;
pub const REPEAT_MS: u32 = 150;
pub const DOUBLE_MS: u32 = 250;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Out {
    Gesture(Gesture),
    /// Hold still pressed: repeat the hold action if it repeats.
    Repeat,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum St {
    Idle,
    Down { t: u32, held: bool, rep: u32 },
    Released { t: u32 },
    /// Ignore until release (after a double, or swallowed by a combo).
    WaitRelease,
}

#[derive(Clone, Copy, Debug)]
pub struct Detector {
    st: St,
    raw: bool,
    raw_since: u32,
    stable: bool,
}

impl Detector {
    pub const fn new() -> Self {
        Detector { st: St::Idle, raw: false, raw_since: 0, stable: false }
    }

    pub fn swallow(&mut self) {
        self.st = St::WaitRelease;
    }

    pub fn pressed(&self) -> bool {
        self.stable
    }

    /// Call every ~10 ms with the raw pin state. `now` in ms (wrapping is fine).
    pub fn poll(&mut self, now: u32, raw: bool, has_double: bool, hold_ms: u32) -> Option<Out> {
        if raw != self.raw {
            self.raw = raw;
            self.raw_since = now;
        }
        if now.wrapping_sub(self.raw_since) >= DEBOUNCE_MS {
            self.stable = self.raw;
        }
        let p = self.stable;
        match self.st {
            St::Idle => {
                if p {
                    self.st = St::Down { t: now, held: false, rep: now };
                }
                None
            }
            St::Down { t, held, rep } => {
                if p {
                    if !held && now.wrapping_sub(t) >= hold_ms {
                        self.st = St::Down { t, held: true, rep: now };
                        Some(Out::Gesture(Gesture::Hold))
                    } else if held && now.wrapping_sub(rep) >= REPEAT_MS {
                        self.st = St::Down { t, held, rep: now };
                        Some(Out::Repeat)
                    } else {
                        None
                    }
                } else if held || now.wrapping_sub(t) >= HOLD_MS {
                    // Released after a hold, or after a long press that never reached its
                    // (longer) hold time, e.g. letting go of the center key at 2 s: no tap.
                    self.st = St::Idle;
                    None
                } else if has_double {
                    self.st = St::Released { t: now };
                    None
                } else {
                    self.st = St::Idle;
                    Some(Out::Gesture(Gesture::Tap))
                }
            }
            St::Released { t } => {
                if p {
                    self.st = St::WaitRelease;
                    Some(Out::Gesture(Gesture::Double))
                } else if now.wrapping_sub(t) >= DOUBLE_MS {
                    self.st = St::Idle;
                    Some(Out::Gesture(Gesture::Tap))
                } else {
                    None
                }
            }
            St::WaitRelease => {
                if !p {
                    self.st = St::Idle;
                }
                None
            }
        }
    }
}

/// All buttons + the two-key combos. Turns raw pin states into actions.
pub struct Pad {
    det: [Detector; BUTTONS],
    combo_t: [Option<u32>; COMBOS.len()],
    combo_fired: [bool; COMBOS.len()],
}

impl Pad {
    pub const fn new() -> Self {
        Pad { det: [Detector::new(); BUTTONS], combo_t: [None; COMBOS.len()], combo_fired: [false; COMBOS.len()] }
    }

    pub fn any_pressed(&self) -> bool {
        self.det.iter().any(|d| d.pressed())
    }

    /// `pressed[i]` = raw state of Button i. Calls `emit` for each action fired this tick.
    pub fn poll(&mut self, now: u32, pressed: [bool; BUTTONS], cfg: &Config, mut emit: impl FnMut(Action)) {
        for (k, &(a, b, ms)) in COMBOS.iter().enumerate() {
            let (a, b) = (a as usize, b as usize);
            if self.det[a].pressed() && self.det[b].pressed() {
                match self.combo_t[k] {
                    None => {
                        // Chord started: neither key fires its own tap/hold now.
                        self.combo_t[k] = Some(now);
                        self.det[a].swallow();
                        self.det[b].swallow();
                    }
                    Some(t) if !self.combo_fired[k] && now.wrapping_sub(t) >= ms => {
                        self.combo_fired[k] = true;
                        emit(cfg.combos[k]);
                    }
                    _ => {}
                }
            } else {
                self.combo_t[k] = None;
                self.combo_fired[k] = false;
            }
        }
        for i in 0..BUTTONS {
            let hold_action = cfg.map[i][Gesture::Hold as usize];
            let hold_ms = if hold_action == Action::CubeOff { OFF_HOLD_MS } else { HOLD_MS };
            let has_double = cfg.map[i][Gesture::Double as usize] != Action::None;
            match self.det[i].poll(now, pressed[i], has_double, hold_ms) {
                Some(Out::Gesture(g)) => emit(cfg.map[i][g as usize]),
                Some(Out::Repeat) if hold_action.repeats() => emit(hold_action),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Feed a press pattern: (duration_ms, pressed). Returns emitted actions.
    fn run(btn: Button, pattern: &[(u32, bool)]) -> ([Action; 16], usize) {
        let cfg = Config::default();
        let mut pad = Pad::new();
        let mut out = [Action::None; 16];
        let mut n = 0;
        let mut now = 0u32;
        for &(dur, on) in pattern {
            for _ in 0..dur / 10 {
                let mut pressed = [false; BUTTONS];
                pressed[btn as usize] = on;
                pad.poll(now, pressed, &cfg, |a| {
                    out[n] = a;
                    n += 1;
                });
                now += 10;
            }
        }
        (out, n)
    }

    #[test]
    fn config_roundtrip_and_validation() {
        let c = Config::default();
        assert_eq!(Config::from_bytes(&c.to_bytes()), Some(c));
        let mut bad = c.to_bytes();
        bad[3] = 200;
        assert_eq!(Config::from_bytes(&bad), None);
        assert_eq!(Config::from_bytes(&bad[..5]), None);
    }

    #[test]
    fn tap_without_double_is_immediate() {
        let (o, n) = run(Button::Left, &[(100, true), (50, false)]);
        assert_eq!(&o[..n], &[Action::Prev]);
    }

    #[test]
    fn tap_with_double_waits_then_fires() {
        let (o, n) = run(Button::Center, &[(100, true), (100, false)]);
        assert_eq!(n, 0, "must wait for double window");
        let (o2, n2) = run(Button::Center, &[(100, true), (400, false)]);
        assert_eq!(&o2[..n2], &[Action::PlayPause]);
        let _ = o;
    }

    #[test]
    fn double_tap() {
        let (o, n) = run(Button::Center, &[(80, true), (100, false), (80, true), (400, false)]);
        assert_eq!(&o[..n], &[Action::Mute]);
    }

    #[test]
    fn hold_repeats_volume() {
        let (o, n) = run(Button::Up, &[(1100, true), (50, false)]);
        assert_eq!(o[0], Action::VolUp);
        assert!(n >= 3, "hold + repeats, got {n}");
        assert!(o[..n].iter().all(|a| *a == Action::VolUp));
    }

    #[test]
    fn bounce_is_ignored() {
        // 5 ms glitches shorter than debounce never register.
        let (_, n) = run(Button::Left, &[(10, true), (10, false), (10, true), (100, false)]);
        assert_eq!(n, 0);
    }

    /// Run several buttons: each entry is (button, from_ms, to_ms) pressed interval.
    fn chord(presses: &[(Button, u32, u32)], total_ms: u32) -> ([Action; 16], usize) {
        let cfg = Config::default();
        let mut pad = Pad::new();
        let mut out = [Action::None; 16];
        let mut n = 0;
        for t in (0..total_ms).step_by(10) {
            let mut pressed = [false; BUTTONS];
            for &(b, from, to) in presses {
                pressed[b as usize] |= t >= from && t < to;
            }
            pad.poll(t, pressed, &cfg, |a| {
                out[n] = a;
                n += 1;
            });
        }
        (out, n)
    }

    #[test]
    fn left_right_chord_fires_shutdown_only() {
        // Left first, Right 40 ms later, both held 2.5 s: no Prev/Next/seek, one Shutdown.
        let (o, n) = chord(&[(Button::Left, 0, 2500), (Button::Right, 40, 2500)], 3000);
        assert_eq!(&o[..n], &[Action::Shutdown]);
    }

    #[test]
    fn up_down_chord_fires_battery_without_volume() {
        let (o, n) = chord(&[(Button::Up, 0, 1300), (Button::Down, 30, 1300)], 1600);
        assert_eq!(&o[..n], &[Action::Battery]);
    }

    #[test]
    fn short_chord_fires_nothing() {
        let (_, n) = chord(&[(Button::Left, 0, 500), (Button::Right, 20, 500)], 900);
        assert_eq!(n, 0);
    }

    #[test]
    fn every_action_has_exactly_one_route() {
        let mut v = 0u8;
        while let Some(a) = Action::from_u8(v) {
            let local = matches!(a, Action::None | Action::CubeOff | Action::Battery);
            let routes = [a.consumer_usage().is_some(), a.system_bit().is_some(), a.needs_host(), local];
            assert_eq!(routes.iter().filter(|r| **r).count(), 1, "{a:?}");
            assert_eq!(a as u8, v);
            v += 1;
        }
        assert_eq!(v, 17);
    }

    #[test]
    fn center_hold_turns_cube_off_after_3s_not_before() {
        let (_, n) = run(Button::Center, &[(2000, true), (400, false)]);
        assert_eq!(n, 0, "2 s hold must not turn off or play");
        let (o, n) = run(Button::Center, &[(3200, true), (50, false)]);
        assert_eq!(&o[..n], &[Action::CubeOff]);
    }

    #[test]
    fn center_hold_stays_cubeoff_whatever_the_config_says() {
        let mut c = Config::default();
        c.map[0][2] = Action::Lock;
        let back = Config::from_bytes(&c.to_bytes()).unwrap();
        assert_eq!(back.map[0][2], Action::CubeOff);
    }
}
