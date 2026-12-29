mod openrazer;
mod tray;

use clap::Parser;
use futures_util::StreamExt;
use ksni::TrayMethods;
use openrazer::{Device, Result};
use std::time::Duration;
use tokio::sync::oneshot;
use tray::{BatteryTray, Reading};
use zbus::Connection;

const POLL: Duration = Duration::from_secs(30);
const RETRY: Duration = Duration::from_secs(5);

#[derive(Parser)]
#[command(
    version,
    about = "Show a Razer device's battery level in the system tray"
)]
struct Args {
    /// Case-insensitive substring of the device name
    #[arg(required_unless_present_any = ["list", "list_all"], conflicts_with_all = ["list", "list_all"])]
    device: Option<String>,
    #[command(flatten)]
    listing: Listing,
    /// Quit if the device is unavailable
    #[arg(short, long)]
    quit_on_disconnect: bool,
}

#[derive(clap::Args)]
struct Listing {
    /// List devices with a battery
    #[arg(short, long, conflicts_with = "list_all")]
    list: bool,
    /// Include devices without a battery
    #[arg(short = 'a', long)]
    list_all: bool,
    /// Print only device names when listing
    #[arg(short, long)]
    parsable: bool,
}

impl Listing {
    async fn print_devices(&self) -> Result<()> {
        let bus = openrazer::connect().await?;
        for serial in openrazer::serials(&bus).await? {
            let device = Device::lookup(&bus, &serial).await?;
            if self.list_all && self.parsable {
                println!("{}", device.name);
                continue;
            }
            let battery = device.has_battery(&bus).await?;
            if !battery && !self.list_all {
                continue;
            }
            println!("{}", device.name);
            if !self.parsable {
                println!(
                    "    Has Battery: {}",
                    if battery { "True" } else { "False" }
                );
            }
        }
        Ok(())
    }
}

#[derive(Default)]
struct Battery {
    previous: Option<u8>,
}

impl Battery {
    fn update(&mut self, level: u8, charging: bool) -> u8 {
        // A sleeping mouse can briefly report zero. Confirm a sudden drop once.
        if level == 0
            && !charging
            && let Some(previous @ 5..) = self.previous.take()
        {
            return previous;
        }
        self.previous = Some(level);
        level
    }
}

#[derive(Default)]
struct Monitor {
    device: Option<Device>,
    battery: Battery,
}

impl Monitor {
    async fn poll(&mut self, bus: &Connection, query: &str) -> Result<Option<Reading>> {
        if self.device.is_none() {
            self.device = openrazer::find(bus, query).await?;
        }
        let Some(device) = &self.device else {
            return Ok(None);
        };
        let (level, charging) = device.read(bus).await?;
        Ok(Some(Reading {
            name: device.name.clone(),
            level: self.battery.update(level, charging),
            charging,
        }))
    }
}

async fn watch(query: &str, quit: bool, tray: &ksni::Handle<BatteryTray>) -> Result<()> {
    let bus = openrazer::connect().await?;
    let mut changes = openrazer::device_changes(&bus).await;
    let mut monitor = Monitor::default();
    let mut displayed = None;
    loop {
        let reading = monitor.poll(&bus, query).await?;
        if reading.is_none() && quit {
            return Ok(());
        }
        if reading != displayed {
            displayed = reading;
            if tray
                .update(|item| item.reading.clone_from(&displayed))
                .await
                .is_none()
            {
                return Ok(());
            }
        }
        let delay = if displayed.is_some() { POLL } else { RETRY };
        // Add/remove signals carry no serial. A wired mouse can even reuse
        // its dongle's path, so discard both the path and battery history.
        tokio::select! {
            () = tokio::time::sleep(delay) => (),
            event = changes.next() => {
                event.ok_or("Device notification stream closed")?;
                monitor = Monitor::default();
            }
        }
    }
}

async fn monitor(query: &str, quit: bool, tray: &ksni::Handle<BatteryTray>) {
    while let Err(error) = watch(query, quit, tray).await {
        eprintln!("OpenRazer: {error}");
        if quit || tray.update(|item| item.reading = None).await.is_none() {
            return;
        }
        tokio::time::sleep(RETRY).await;
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let args = Args::parse();
    let Some(query) = args.device else {
        return args.listing.print_devices().await;
    };
    let query = query.to_lowercase();
    let (exit, exited) = oneshot::channel();
    let tray = BatteryTray {
        reading: None,
        exit: Some(exit),
    }
    .spawn()
    .await?;
    tokio::select! {
        () = monitor(&query, args.quit_on_disconnect, &tray) => (),
        _ = exited => (),
        _ = tokio::signal::ctrl_c() => (),
    }
    tray.shutdown().await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn listing_and_device_selection_are_exclusive() {
        assert!(Args::try_parse_from(["tray"]).is_err());
        assert!(Args::try_parse_from(["tray", "--list", "--list-all"]).is_err());
        assert!(Args::try_parse_from(["tray", "--list", "mouse"]).is_err());
        let args = Args::try_parse_from(["tray", "-a", "-p"]).unwrap();
        assert!(args.listing.list_all && args.listing.parsable);
        assert!(Args::try_parse_from(["tray", "mouse", "-q"]).is_ok());
    }

    #[test]
    fn zero_is_confirmed_once() {
        let mut battery = Battery::default();
        for (level, charging, expected) in [
            (0, false, 0),
            (55, false, 55),
            (0, false, 55),
            (55, false, 55),
            (0, false, 55),
            (0, false, 0),
            (90, false, 90),
            (0, true, 0),
            (5, false, 5),
            (0, false, 5),
            (0, true, 0),
            (4, false, 4),
            (0, false, 0),
        ] {
            assert_eq!(battery.update(level, charging), expected);
        }
    }
}
