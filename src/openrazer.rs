use futures_util::{Stream, StreamExt, stream};
use std::{error::Error, time::Duration};
use zbus::Connection;

const POWER: &str = "razer.device.power";
pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub struct Device {
    pub name: String,
    path: String,
}

pub async fn connect() -> Result<Connection> {
    Ok(zbus::connection::Builder::session()
        .method_timeout(Duration::from_secs(5))
        .build()
        .await?)
}

async fn call<T: for<'a> zbus::wire::DynamicDeserialize<'a>>(
    bus: &Connection,
    path: &str,
    interface: &str,
    method: &str,
) -> zbus::Result<T> {
    bus.call_method(Some("org.razer"), path, Some(interface), method, &())
        .await?
        .body()
        .deserialize()
}

fn supports_battery(xml: &str) -> Result<bool> {
    let options = roxmltree::ParsingOptions {
        allow_dtd: true,
        nodes_limit: 10000,
        ..Default::default()
    };
    let doc = roxmltree::Document::parse_with_options(xml, options)?;
    Ok(doc.root_element().children().any(|node| {
        node.has_tag_name("interface")
            && node.attribute("name") == Some(POWER)
            && node.children().any(|method| {
                method.has_tag_name("method") && method.attribute("name") == Some("getBattery")
            })
    }))
}

pub async fn device_changes(bus: &Connection) -> impl Stream<Item = zbus::Message> + Unpin {
    let subscribe = async {
        zbus::Proxy::new(bus, "org.razer", "/org/razer", "razer.devices")
            .await?
            .receive_all_signals()
            .await
    };
    match subscribe.await {
        Ok(signals) => signals.left_stream(),
        Err(error) => {
            eprintln!("OpenRazer device notifications unavailable, using polling: {error}");
            stream::pending().right_stream()
        }
    }
}

pub async fn serials(bus: &Connection) -> Result<Vec<String>> {
    Ok(call(bus, "/org/razer", "razer.devices", "getDevices").await?)
}

pub async fn find(bus: &Connection, query: &str) -> Result<Option<Device>> {
    for serial in serials(bus).await? {
        // A device may disappear between getDevices and inspection.
        match Device::matching(bus, &serial, query).await {
            Ok(Some(device)) => return Ok(Some(device)),
            Ok(None) => {}
            Err(error) => eprintln!("OpenRazer device {serial}: {error}"),
        }
    }
    Ok(None)
}

fn battery_percent(level: f64) -> Result<u8> {
    if !(0.0..=100.0).contains(&level) {
        return Err(format!("Invalid battery level: {level}").into());
    }
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "Validated percentages fit in u8 and the tray displays whole percent"
    )]
    let percent = level as u8;
    Ok(percent)
}

impl Device {
    pub async fn lookup(bus: &Connection, serial: &str) -> Result<Self> {
        let path = format!("/org/razer/device/{serial}");
        let name = call(bus, &path, "razer.device.misc", "getDeviceName").await?;
        Ok(Self { name, path })
    }

    pub async fn has_battery(&self, bus: &Connection) -> Result<bool> {
        let xml: String = call(
            bus,
            &self.path,
            "org.freedesktop.DBus.Introspectable",
            "Introspect",
        )
        .await?;
        supports_battery(&xml)
    }

    async fn matching(bus: &Connection, serial: &str, query: &str) -> Result<Option<Self>> {
        let device = Self::lookup(bus, serial).await?;
        if device.name.to_lowercase().contains(query) && device.has_battery(bus).await? {
            return Ok(Some(device));
        }
        Ok(None)
    }

    pub async fn read(&self, bus: &Connection) -> Result<(u8, bool)> {
        let level: f64 = call(bus, &self.path, POWER, "getBattery").await?;
        let level = battery_percent(level)?;
        let charging = call(bus, &self.path, POWER, "isCharging").await?;
        Ok((level, charging))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn battery_percent_checks_bounds_and_discards_fractions() {
        assert_eq!(battery_percent(0.0).unwrap(), 0);
        assert_eq!(battery_percent(99.9).unwrap(), 99);
        assert_eq!(battery_percent(100.0).unwrap(), 100);
        for invalid in [-0.1, 100.1, f64::NAN, f64::INFINITY] {
            assert!(battery_percent(invalid).is_err());
        }
    }

    #[test]
    fn discovery_ignores_child_devices_and_rejects_broken_xml() {
        let xml = r#"<node><node name="child"><interface name="razer.device.power"><method name="getBattery"/></interface></node></node>"#;
        assert!(!supports_battery(xml).unwrap());
        assert!(supports_battery("<node>").is_err());
    }

    #[test]
    fn battery_requires_power_interface() {
        let xml = r#"<!DOCTYPE node SYSTEM "http://www.freedesktop.org/standards/dbus/1.0/introspect.dtd"><node><interface name="razer.device.power"><method name="getBattery"/></interface></node>"#;
        assert!(supports_battery(xml).unwrap());
        assert!(!supports_battery(&xml.replace("power", "misc")).unwrap());
        assert!(!supports_battery(&xml.replace("getBattery", "isCharging")).unwrap());
    }
}
