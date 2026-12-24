//! Android phones that allow USB debugging say more, and never something old: these are the numbers on
//! their own screen. Asked through adb's server, which Deck, Cast and Android Studio use too.

use crate::device::{Device, Kind, Link};
use std::io::{Error, ErrorKind, Read, Result, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

const PATIENCE: Duration = Duration::from_secs(3);
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// Far more than the answers here ever are.
const LONGEST: u64 = 64 * 1024;

struct Server(TcpStream);

impl Server {
    fn reach() -> Result<Self> {
        let address = SocketAddr::from((Ipv4Addr::LOCALHOST, 5037));
        let stream = TcpStream::connect_timeout(&address, Duration::from_millis(300))?;
        stream.set_read_timeout(Some(PATIENCE))?;
        stream.set_write_timeout(Some(PATIENCE))?;
        Ok(Self(stream))
    }

    fn ask(&mut self, what: &str) -> Result<()> {
        write!(self.0, "{:04x}{what}", what.len())?;
        let mut answer = [0; 4];
        self.0.read_exact(&mut answer)?;
        let well = &answer == b"OKAY";
        well.then_some(()).ok_or(Error::from(ErrorKind::Other))
    }

    fn rest(self) -> Result<String> {
        let mut text = Vec::new();
        self.0.take(LONGEST).read_to_end(&mut text)?;
        Ok(String::from_utf8_lossy(&text).into_owned())
    }
}

/// Serial and model of every device on USB that is ready. Those on Wi-Fi have an address with a port.
fn listed(text: &str) -> Vec<(String, String)> {
    let device = |line: &str| {
        let mut words = line.split_whitespace();
        let serial = words.next()?;
        if words.next()? != "device" || serial.contains(':') || serial.contains("._tcp") {
            return None;
        }
        let model = words.find_map(|word| word.strip_prefix("model:"));
        Some((serial.into(), model.unwrap_or(serial).replace('_', " ")))
    };
    // The answer begins with its length, four digits right before the first serial.
    let text = text.get(4..).unwrap_or_default();
    text.lines().filter_map(device).collect()
}

/// Level and whether it charges, from `dumpsys battery`.
fn battery(text: &str) -> Option<(u8, bool)> {
    let value = |name: &str| {
        text.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            (key.trim() == name).then(|| value.trim().parse::<u32>().ok())?
        })
    };
    let (level, scale) = (value("level")?, value("scale").unwrap_or(100));
    // 2 is charging, 5 is full and still on the cable.
    let charging = matches!(value("status"), Some(2 | 5));
    let level = (level * 100).checked_div(scale)?.min(100);
    Some((level as u8, charging))
}

fn device(serial: String, model: String) -> Result<Device> {
    let mut server = Server::reach()?;
    server.ask(&format!("host:transport:{serial}"))?;
    server.ask("shell:dumpsys battery")?;
    let (level, charging) = battery(&server.rest()?).ok_or(Error::from(ErrorKind::InvalidData))?;
    Ok(Device {
        id: serial,
        name: model,
        kind: Kind::Phone,
        link: Link::Cable,
        level,
        rough: false,
        charging,
        away: false,
        told: None,
        minutes: None,
        health: None,
    })
}

fn program() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let known = local.iter().flat_map(|local| {
        ["Android/Sdk/platform-tools", "Programs/CastNoah"].map(|folder| local.join(folder))
    });
    let path = std::env::var_os("PATH").unwrap_or_default();
    (known.chain([PathBuf::from(r"C:\platform-tools")]))
        .chain(std::env::split_paths(&path))
        .map(|folder| folder.join("adb.exe"))
        .find(|file| file.is_file())
}

/// Starts the server, if adb is on this PC. Without it Windows' own numbers have to do.
fn start() {
    let Some(program) = program() else { return };
    let mut command = Command::new(program);
    command
        .arg("start-server")
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // The server would hold on to the folder it was started in.
    if let Some(home) = std::env::home_dir() {
        command.current_dir(home);
    }
    let _ = command.status();
}

#[derive(Default)]
pub struct Adb {
    started: bool,
}

impl Adb {
    /// Puts what the phones say themselves in place of what Windows heard about them.
    pub fn improve(&mut self, devices: &mut Vec<Device>) {
        let phone = devices.iter().any(|device| device.link == Link::Cable);
        let mut server = Server::reach();
        if server.is_err() && phone && !self.started {
            self.started = true;
            start();
            server = Server::reach();
        }
        let list = server.and_then(|mut server| {
            server.ask("host:devices-l")?;
            server.rest()
        });
        for (serial, model) in listed(&list.unwrap_or_default()) {
            if let Ok(found) = device(serial, model) {
                merge(devices, found);
            }
        }
    }
}

fn merge(devices: &mut Vec<Device>, found: Device) {
    match devices
        .iter_mut()
        .find(|device| device.id.eq_ignore_ascii_case(&found.id))
    {
        // Windows has the name the owner gave it.
        Some(known) if !known.name.is_empty() => {
            *known = Device {
                name: std::mem::take(&mut known.name),
                ..found
            };
        }
        Some(known) => *known = found,
        None => devices.push(found),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::device::sample;

    #[test]
    fn only_ready_phones_on_usb_are_listed() {
        let text = "00c8A1B2C3D4   device product:x model:My_Phone device:y transport_id:1\n\
            E5F6     unauthorized transport_id:2\n\
            192.0.2.7:5555 device product:x model:Other device:y transport_id:3\n\
            G7H8     device\n";
        let expected = [("A1B2C3D4", "My Phone"), ("G7H8", "G7H8")];
        assert_eq!(listed(text), expected.map(|(a, b)| (a.into(), b.into())));
        assert_eq!(listed("0000"), []);
        assert_eq!(listed(""), []);
    }

    #[test]
    fn the_battery_is_read_from_its_dump() {
        let dump = |status: u8, level: u8, scale: u8| {
            format!(
                "Current Battery Service state:\n  Charge counter: 2474640\n  status: {status}\n  \
                 health: 2\n  level: {level}\n  scale: {scale}\n  voltage: 3944\n"
            )
        };
        assert_eq!(battery(&dump(2, 63, 100)), Some((63, true)));
        assert_eq!(battery(&dump(5, 100, 100)), Some((100, true)));
        assert_eq!(battery(&dump(3, 1, 4)), Some((25, false)));
        assert_eq!(battery(&dump(3, 1, 0)), None);
        assert_eq!(battery("Can't find service: battery"), None);
    }

    #[test]
    fn a_phone_both_found_is_one_with_the_better_level() {
        let own = Device {
            rough: true,
            name: "Ann's phone".into(),
            ..sample("a1", 43)
        };
        let mut all = vec![own, sample("B2", 9)];
        merge(&mut all, sample("A1", 63));
        merge(&mut all, sample("C3", 50));
        let seen: Vec<_> = all.iter().map(|d| (&*d.name, d.level, d.rough)).collect();
        let expected = [
            ("Ann's phone", 63, false),
            ("B2", 9, false),
            ("C3", 50, false),
        ];
        assert_eq!(seen, expected);
    }
}
