use std::{collections::HashMap, error::Error, time::Duration};

use hidapi::{HidApi, HidDevice};
use keyboard_types::Code as C;

const ESS75_VID: u16 = 0x2e3c;
const ESS75_PID: u16 = 0xc368;

const ROWS: usize = 6;
const COLS: usize = 16;

const fn k(code: C) -> Option<C> {
    Some(code)
}

const X: Option<C> = None;

static LAYOUT: [[Option<C>; COLS]; ROWS] = [
    [k(C::Escape), X, k(C::F1), k(C::F2), k(C::F3), k(C::F4), k(C::F5), k(C::F6), k(C::F7), k(C::F8), k(C::F9), k(C::F10), k(C::F11), k(C::F12), k(C::Delete), X],
    [k(C::Backquote), k(C::Digit1), k(C::Digit2), k(C::Digit3), k(C::Digit4), k(C::Digit5), k(C::Digit6), k(C::Digit7), k(C::Digit8), k(C::Digit9), k(C::Digit0), k(C::Minus), k(C::Equal), X, k(C::Backspace), k(C::Home)],
    [k(C::Tab), k(C::KeyQ), k(C::KeyW), k(C::KeyE), k(C::KeyR), k(C::KeyT), k(C::KeyY), k(C::KeyU), k(C::KeyI), k(C::KeyO), k(C::KeyP), k(C::BracketLeft), k(C::BracketRight), X, k(C::Backslash), k(C::End)],
    [k(C::CapsLock), X, k(C::KeyA), k(C::KeyS), k(C::KeyD), k(C::KeyF), k(C::KeyG), k(C::KeyH), k(C::KeyJ), k(C::KeyK), k(C::KeyL), k(C::Semicolon), k(C::Quote), X, k(C::Enter), k(C::PageUp)],
    [k(C::ShiftLeft), X, k(C::KeyZ), k(C::KeyX), k(C::KeyC), k(C::KeyV), k(C::KeyB), k(C::KeyN), k(C::KeyM), k(C::Comma), k(C::Period), k(C::Slash), X, k(C::ShiftRight), k(C::ArrowUp), k(C::PageDown)],
    [k(C::ControlLeft), k(C::MetaLeft), k(C::AltLeft), X, X, X, k(C::Space), X, X, X, k(C::AltRight), k(C::Fn), X, k(C::ArrowLeft), k(C::ArrowDown), k(C::ArrowRight)],
];

const KEY_MASK: [u8; 16] = [
    0x3f, 0x26, 0x3f, 0x1f, 0x1f, 0x1f, 0x3f, 0x1f, 0x1f, 0x1f, 0x3f, 0x3f, 0x0f, 0x31, 0x3f, 0x3f,
];

fn code_for(col: u8, row: u8) -> Option<C> {
    return *LAYOUT.get(row as usize)?.get(col as usize)?
}

fn frame(cmd: u8, mask: &[u8]) -> [u8; 64] {
    let mut b = [0u8; 64];
    b[0] = 0x01;
    b[1] = 0x21;
    b[5] = 0x18;
    b[6] = cmd;
    b[7..7 + mask.len()].copy_from_slice(mask);
    b
}

fn send(dev: &HidDevice, data: &[u8; 64]) {
    if dev.write(data).is_err() {
        let mut v = [0u8; 65];
        v[1..].copy_from_slice(data);
        let _ = dev.write(&v);
    }
}

fn parse_report(buf: &[u8; 64], last: &mut HashMap<(u8, u8), u16>) -> Option<KeyEvent> {
    if buf[0] == 0x01 && buf[1] == 0x21 && buf[6] == 0x01 && (buf[5] == 5 || buf[5] == 3) {
        let (row, col) = (buf[7], buf[8]);
        let depth = u16::from_le_bytes([buf[9], buf[10]]);
        if last.insert((row, col), depth) != Some(depth) {
            return Some(KeyEvent { row, col, depth });
        }
    }

    None
}

pub struct KeyEvent {
    pub row: u8,
    pub col: u8,
    pub depth: u16,
}

impl KeyEvent {
    pub fn percent(&self) -> f32 {
        self.depth as f32 / 170.0 * 100.0
    }

    pub fn key(&self) -> Option<C> {
        code_for(self.col, self.row)
    }
}

pub struct Ess75HE {
    dev: HidDevice,
    buf: [u8; 64],
    last: HashMap<(u8, u8), u16>,
}

impl Ess75HE {
    pub fn open() -> Result<Self, Box<dyn Error>> {
        let api = HidApi::new()?;

        let info = api
            .device_list()
            .filter(|d| d.vendor_id() == ESS75_VID && d.product_id() == ESS75_PID)
            .find(|d| d.usage_page() >= 0xFF00)
            .ok_or("interface vendor-defined tidak ditemukan")?;

        let dev = info.open_device(&api)?;

        Ok(Self {
            dev: dev,
            buf: [0u8; 64],
            last: HashMap::new(),
        })
    }

    pub fn enable_analog(&mut self) -> Result<(), Box<dyn Error>> {
        send(&self.dev, &frame(0x02, &KEY_MASK));
        Ok(())
    }

    pub fn disable_analog(&mut self) -> Result<(), Box<dyn Error>> {
        send(&self.dev, &frame(0x03, &[]));
        Ok(())
    }

    pub fn poll(&mut self, timeout: Duration) -> Result<Option<KeyEvent>, Box<dyn Error>> {
        let n = match self
            .dev
            .read_timeout(&mut self.buf, timeout.as_millis() as i32)
        {
            Ok(n) => n,
            Err(e) => {
                if e.to_string().contains("Interrupted") {
                    return Ok(None);
                }
                return Err(e.into());
            }
        };

        if n < 11 {
            return Ok(None);
        }

        let res = parse_report(&self.buf, &mut self.last);
        Ok(res)
    }
}

impl Drop for Ess75HE {
    fn drop(&mut self) {
        self.disable_analog().unwrap();
    }
}
