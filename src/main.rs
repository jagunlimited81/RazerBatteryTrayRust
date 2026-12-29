mod openrazer;
mod tray;

use clap::Parser;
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

#[derive(Default)]
struct Battery {
    previous: Option<u8>,
    pending_zero: bool,
}

impl Battery {
    fn update(&mut self, level: u8, charging: bool) -> u8 {
        // A sleeping mouse can briefly report zero. Confirm a sudden drop once.
        if level == 0
            && !charging
            && !self.pending_zero
            && let Some(previous @ 5..) = self.previous
        {
            self.pending_zero = true;
            return previous;
        }
        self.pending_zero = false;
        self.previous = Some(level);
        level
    }
}

#[derive(Default)]
struct Monitor {
    bus: Option<Connection>,
    device: Option<Device>,
    battery: Battery,
}

impl Monitor {
    async fn poll(&mut self, query: &str) -> Result<Option<Reading>> {
        if self.bus.is_none() {
            self.bus = Some(openrazer::connect().await?);
        }
        let bus = self.bus.as_ref().unwrap();
        if self.device.is_none() {
            self.device = openrazer::devices(bus)
                .await?
                .into_iter()
                .find(|d| d.battery && d.name.to_lowercase().contains(query));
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

async fn monitor(query: &str, quit: bool, tray: &ksni::Handle<BatteryTray>) {
    let mut monitor = Monitor::default();
    let mut displayed = None;
    loop {
        let reading = match monitor.poll(query).await {
            Ok(reading) => reading,
            Err(error) => {
                eprintln!("OpenRazer: {error}");
                monitor = Monitor::default();
                None
            }
        };
        if reading.is_none() && quit {
            return;
        }
        if reading != displayed {
            displayed = reading;
            if tray
                .update(|item| item.reading.clone_from(&displayed))
                .await
                .is_none()
            {
                return;
            }
        }
        tokio::time::sleep(if displayed.is_some() { POLL } else { RETRY }).await;
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let args = Args::parse();
    let Some(query) = args.device else {
        let bus = openrazer::connect().await?;
        for device in openrazer::devices(&bus).await? {
            if device.battery || args.listing.list_all {
                println!("{}", device.name);
                if !args.listing.parsable {
                    println!(
                        "    Has Battery: {}",
                        if device.battery { "True" } else { "False" }
                    );
                }
            }
        }
        return Ok(());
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
            (4, false, 4),
            (0, false, 0),
        ] {
            assert_eq!(battery.update(level, charging), expected);
        }
    }
}
