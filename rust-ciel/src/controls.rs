//! Optional Pi 4 input. No device file is opened without explicit opt-in.
use std::fs::{File, OpenOptions};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd};
use std::time::{Duration, Instant};

pub const NAMES: [&str; 16] = [
    "A", "B", "X", "Y", "Select", "L2", "Start", "L3", "R3", "L1", "R1", "Haut", "Bas", "Gauche",
    "Droite", "R2",
];
#[derive(Copy, Clone)]
struct Axis {
    channel: u8,
    min: i32,
    center: i32,
    max: i32,
    dead: i32,
    sign: i32,
}
impl Axis {
    fn normalized(self, raw: u16) -> i16 {
        let d = i32::from(raw) - self.center;
        let range = if d < 0 {
            self.center - self.min
        } else {
            self.max - self.center
        };
        let fraction = (d.abs() - self.dead).clamp(0, range - self.dead);
        (self.sign * d.signum() * fraction * 32767 / (range - self.dead)) as i16
    }
}
#[derive(Default)]
struct Config {
    enabled: bool,
    pins: Vec<(u8, usize)>,
    axes: [Option<Axis>; 4],
    usb: Option<[u8; 16]>,
    debounce: Option<u64>,
    dead: Option<i16>,
}
fn invalid() -> io::Error {
    io::Error::from(io::ErrorKind::InvalidInput)
}
fn number<T: std::str::FromStr>(v: &str) -> io::Result<T> {
    v.parse().map_err(|_| invalid())
}
impl Config {
    fn parse(text: &str) -> io::Result<Self> {
        let mut c = Self::default();
        let mut keys = std::collections::HashSet::new();
        for line in text.lines() {
            let line = line.split('#').next().unwrap().trim();
            if line.is_empty() {
                continue;
            }
            let (k, v) = line.split_once('=').ok_or_else(invalid)?;
            let (k, v) = (k.trim(), v.trim());
            if !keys.insert(k) {
                return Err(invalid());
            }
            match k {
                "gpio" => c.enabled = number(v)?,
                "debounce_ms" => {
                    let n = number(v)?;
                    if !(1..=100).contains(&n) {
                        return Err(invalid());
                    }
                    c.debounce = Some(n);
                }
                "usb_dead" => {
                    let n = number(v)?;
                    if !(0..=24000).contains(&n) {
                        return Err(invalid());
                    }
                    c.dead = Some(n);
                }
                "usb" => {
                    let map: [u8; 16] = v
                        .split_whitespace()
                        .map(number)
                        .collect::<io::Result<Vec<_>>>()?
                        .try_into()
                        .map_err(|_| invalid())?;
                    let mut sorted = map;
                    sorted.sort_unstable();
                    if sorted != std::array::from_fn(|i| i as u8) {
                        return Err(invalid());
                    }
                    c.usb = Some(map);
                }
                "LX" | "LY" | "RX" | "RY" => {
                    let [channel, min, center, max, dead, sign]: [i32; 6] = v
                        .split_whitespace()
                        .map(number)
                        .collect::<io::Result<Vec<_>>>()?
                        .try_into()
                        .map_err(|_| invalid())?;
                    if !(0..=7).contains(&channel)
                        || !(0..=1023).contains(&min)
                        || !(0..=1023).contains(&center)
                        || !(0..=1023).contains(&max)
                        || !(0..=511).contains(&dead)
                        || min + dead >= center
                        || center + dead >= max
                        || !matches!(sign, -1 | 1)
                        || c.axes
                            .iter()
                            .flatten()
                            .any(|a| i32::from(a.channel) == channel)
                    {
                        return Err(invalid());
                    }
                    let i = match k {
                        "LX" => 0,
                        "LY" => 1,
                        "RX" => 2,
                        _ => 3,
                    };
                    c.axes[i] = Some(Axis {
                        channel: channel as u8,
                        min,
                        center,
                        max,
                        dead,
                        sign,
                    });
                }
                _ => {
                    let id = NAMES
                        .iter()
                        .position(|name| *name == k)
                        .ok_or_else(invalid)?;
                    let pin = number(v)?;
                    // Reserve ID EEPROM, SPI0 bus and chip selects.
                    if !matches!(pin,2..=6|12..=27) || c.pins.iter().any(|(p, _)| *p == pin) {
                        return Err(invalid());
                    }
                    c.pins.push((pin, id));
                }
            }
        }
        if c.enabled && c.pins.is_empty() && c.axes.iter().all(Option::is_none) {
            return Err(invalid());
        }
        Ok(c)
    }
}

struct Filter {
    stable: u16,
    last: u16,
    since: [Instant; 16],
}
impl Filter {
    fn apply(&mut self, raw: u16, now: Instant, delay: Duration) -> u16 {
        for (i, t) in self.since.iter_mut().enumerate() {
            let bit = 1 << i;
            if (self.last ^ raw) & bit != 0 {
                *t = now;
            } else if now.duration_since(*t) >= delay {
                self.stable = (self.stable & !bit) | (raw & bit);
            }
        }
        self.last = raw;
        self.stable
    }
}

// Linux UAPI gpio.h (GPIO character device v1) and spi/spidev.h.
// All line requests are inputs, active low with external pull-ups.
#[repr(C)]
struct Lines {
    offsets: [u32; 64],
    flags: u32,
    values: [u8; 64],
    label: [u8; 32],
    count: u32,
    fd: i32,
}
#[repr(C)]
#[derive(Default)]
struct Transfer {
    tx: u64,
    rx: u64,
    len: u32,
    speed: u32,
    delay: u16,
    bits: u8,
    cs: u8,
    extra: [u8; 4],
}
const _: () = assert!(std::mem::size_of::<Lines>() == 364 && std::mem::size_of::<Transfer>() == 32);
extern "C" {
    fn ioctl(fd: i32, request: std::ffi::c_ulong, ...) -> i32;
}
fn command<T>(file: &File, request: std::ffi::c_ulong, data: &mut T) -> io::Result<i32> {
    // Pointers to the matching C layout remain live for this blocking call.
    let result = unsafe { ioctl(file.as_raw_fd(), request, data as *mut T) };
    if result < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(result)
    }
}
fn adc(spi: &File, channel: u8) -> io::Result<u16> {
    let tx = [1, (8 | channel) << 4, 0];
    let mut rx = [0u8; 3];
    let mut msg = Transfer {
        tx: tx.as_ptr() as u64,
        rx: rx.as_mut_ptr() as u64,
        len: 3,
        speed: 500_000,
        bits: 8,
        ..Default::default()
    };
    if command(spi, 0x40206b00, &mut msg)? != 3 {
        return Err(invalid());
    }
    Ok(u16::from_be_bytes([rx[1] & 3, rx[2]]))
}
struct Hardware {
    lines: Option<File>,
    spi: Option<File>,
    filter: Filter,
}
impl Hardware {
    fn open(c: &Config) -> io::Result<Self> {
        let mut lines = None;
        if !c.pins.is_empty() {
            let mut req = Lines {
                offsets: [0; 64],
                flags: 1 | 4,
                values: [0; 64],
                label: [0; 32],
                count: c.pins.len() as u32,
                fd: -1,
            };
            req.label[..8].copy_from_slice(b"tiloloti");
            for (p, (pin, _)) in req.offsets.iter_mut().zip(&c.pins) {
                *p = (*pin).into();
            }
            command(&File::open("/dev/gpiochip0")?, 0xc16cb403, &mut req)?;
            if req.fd < 0 {
                return Err(invalid());
            }
            // A successful GET_LINEHANDLE returns a newly owned descriptor.
            lines = Some(unsafe { File::from_raw_fd(req.fd) });
        }
        let mut spi = None;
        if c.axes.iter().any(Option::is_some) {
            let f = OpenOptions::new()
                .read(true)
                .write(true)
                .open("/dev/spidev0.0")?;
            let mut mode = 0u8;
            command(&f, 0x80016b01, &mut mode)?;
            if mode != 0 {
                return Err(invalid());
            }
            spi = Some(f);
        }
        Ok(Self {
            lines,
            spi,
            filter: Filter {
                stable: 0,
                last: 0,
                since: [Instant::now(); 16],
            },
        })
    }
    fn read(&mut self, c: &Config, raw: &mut [Option<u16>; 4]) -> io::Result<(u16, [i16; 4])> {
        let mut bits = 0;
        if let Some(lines) = &self.lines {
            let mut values = [0u8; 64];
            command(lines, 0xc040b408, &mut values)?;
            for (&v, &(_, button)) in values.iter().zip(&c.pins) {
                if v != 0 {
                    bits |= 1 << button;
                }
            }
        }
        let mut axes = [0; 4];
        if let Some(spi) = &self.spi {
            for (i, a) in c.axes.iter().enumerate() {
                if let Some(a) = a {
                    let n = adc(spi, a.channel)?;
                    raw[i] = Some(n);
                    axes[i] = a.normalized(n);
                }
            }
        }
        Ok((
            self.filter.apply(
                bits,
                Instant::now(),
                Duration::from_millis(c.debounce.unwrap_or(20)),
            ),
            axes,
        ))
    }
}
#[derive(Default)]
pub struct Controls {
    config: Config,
    device: Option<Hardware>,
    error: bool,
    pub raw: [Option<u16>; 4],
}
impl Controls {
    pub fn load() -> Self {
        let Some(path) = std::env::var_os("CIEL_CONTROLS") else {
            return Self::default();
        };
        let mut c = Self::default();
        match std::fs::read_to_string(path).and_then(|s| Config::parse(&s)) {
            Ok(conf) => {
                c.config = conf;
                if c.config.enabled {
                    match Hardware::open(&c.config) {
                        Ok(h) => c.device = Some(h),
                        Err(e) => c.fail(e),
                    }
                }
            }
            Err(e) => c.fail(e),
        }
        c
    }
    fn fail(&mut self, e: io::Error) {
        eprintln!("Commandes tiloloti indisponibles : {e}");
        self.device = None;
        self.raw = [None; 4];
        self.error = true;
    }
    pub fn status(&self) -> &'static str {
        if self.error {
            "GPIO indisponible · vérifier la configuration"
        } else if self.device.is_some() {
            "GPIO actif"
        } else {
            "GPIO désactivé"
        }
    }
    pub fn merge(&mut self, usb: u16, mut axes: [i16; 4]) -> (u16, [i16; 4]) {
        let mut buttons = usb;
        if let Some(mapping) = self.config.usb {
            buttons = 0;
            for (i, k) in mapping.into_iter().enumerate() {
                buttons |= ((usb >> k) & 1) << i;
            }
        }
        for axis in &mut axes {
            if axis.unsigned_abs() <= self.config.dead.unwrap_or(8500) as u16 {
                *axis = 0;
            }
        }
        if let Some(h) = &mut self.device {
            match h.read(&self.config, &mut self.raw) {
                Ok((b, a)) => {
                    buttons |= b;
                    for i in 0..4 {
                        if a[i].unsigned_abs() > axes[i].unsigned_abs() {
                            axes[i] = a[i];
                        }
                    }
                }
                Err(e) => self.fail(e),
            }
        }
        (buttons, axes)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calibration() {
        let c = Config::parse("gpio=true\nA=17\nLX=2 20 500 1000 50 -1").unwrap();
        let a = c.axes[0].unwrap();
        assert_eq!(
            [0, 490, 545, 775, 1023].map(|n| a.normalized(n)),
            [32767, 0, 0, -16383, -32767]
        );
        for bad in [
            "A=9",
            "A=17\nB=17",
            "LX=0 0 30 100 50 1",
            "gpio=true",
            "LX=8 0 512 1023 60 1",
            "gpio=true\nA=100",
        ] {
            assert!(Config::parse(bad).is_err());
        }
    }
    #[test]
    fn bounce() {
        let t = Instant::now();
        let mut f = Filter {
            stable: 0,
            last: 0,
            since: [t; 16],
        };
        let sequence = [(0, 1), (3, 0), (8, 1), (24, 1), (29, 1), (33, 0), (55, 0)];
        assert_eq!(
            sequence.map(|(ms, v)| f.apply(
                v,
                t + Duration::from_millis(ms),
                Duration::from_millis(20)
            )),
            [0, 0, 0, 0, 1, 1, 0]
        );
    }
    #[test]
    fn remap_usb() {
        let config = Config::parse("usb=1 0 2 3 4 5 6 7 8 9 10 11 12 13 14 15").unwrap();
        let mut c = Controls {
            config,
            ..Default::default()
        };
        assert_eq!(c.merge(1, [26, 8600, 0, 0]), (2, [0, 8600, 0, 0]));
    }
}
