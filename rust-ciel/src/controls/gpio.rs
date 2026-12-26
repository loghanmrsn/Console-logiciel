use super::*;
use std::fs::{File, OpenOptions};
use std::os::fd::{AsRawFd, FromRawFd};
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
pub(super) struct Hardware {
    lines: Option<File>,
    spi: Option<File>,
    filter: Filter,
}
impl Hardware {
    pub(super) fn open(c: &Config) -> io::Result<Self> {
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
    pub(super) fn read(
        &mut self,
        c: &Config,
        raw: &mut [Option<u16>; 4],
    ) -> io::Result<(u16, [i16; 4])> {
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
