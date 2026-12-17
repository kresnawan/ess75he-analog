use std::{collections::HashMap, error::Error, time::Duration};

use hidapi::{HidApi, HidDevice};

const ESS75_VID: u16 = 0x2e3c;
const ESS75_PID: u16 = 0xc368;

// const MAX_DEPTH: f32 = 170.0;
// const SEND_HEARTBEAT: bool = false;

const KEY_MASK: [u8; 16] = [
    0x3f, 0x26, 0x3f, 0x1f, 0x1f, 0x1f, 0x3f, 0x1f, 0x1f, 0x1f, 0x3f, 0x3f, 0x0f, 0x31, 0x3f, 0x3f,
];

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

pub fn parse_report(buf: &[u8; 64], last: &mut HashMap<(u8, u8), u16>) -> Option<KeyEvent> {
    if buf[0] == 0x01 && buf[1] == 0x21 && buf[6] == 0x01 && (buf[5] == 5 || buf[5] == 3) {
        let (row, col) = (buf[7], buf[8]);
        let depth = u16::from_le_bytes([buf[9], buf[10]]);
        if last.insert((row, col), depth) != Some(depth) {
            return Some(KeyEvent {row, col, depth})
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
}

pub struct Ess75HE {
    dev: HidDevice,
    buf: [u8; 64],
    last: HashMap<(u8, u8), u16>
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

        Ok(Self { dev: dev, buf: [0u8; 64], last: HashMap::new() })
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
        let n = match self.dev.read_timeout(&mut self.buf, timeout.as_millis() as i32) {
            Ok(n) => n,
            Err(e) => {
                if e.to_string().contains("Interrupted") {
                    return Ok(None)
                }
                return Err(e.into());
            }
        };

        if n < 11 {
            return Ok(None)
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
