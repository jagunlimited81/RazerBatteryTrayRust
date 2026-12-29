use ksni::{Icon, MenuItem, Status, ToolTip, Tray, menu::StandardItem};
use tokio::sync::oneshot;

const ICON_SIZE: usize = 32 * 32 * 4;
const ICONS: &[u8; 202 * ICON_SIZE] = include_bytes!(concat!(env!("OUT_DIR"), "/icons.argb"));

#[derive(Clone, PartialEq)]
pub struct Reading {
    pub name: String,
    pub level: u8,
    pub charging: bool,
}

pub struct BatteryTray {
    pub reading: Option<Reading>,
    pub exit: Option<oneshot::Sender<()>>,
}

impl Tray for BatteryTray {
    const MENU_ON_ACTIVATE: bool = true;

    fn id(&self) -> String {
        "razer-battery-tray".into()
    }

    fn title(&self) -> String {
        self.reading
            .as_ref()
            .map_or_else(|| "Razer Battery Tray".into(), |r| r.name.clone())
    }

    fn status(&self) -> Status {
        if self.reading.is_some() {
            Status::Active
        } else {
            Status::Passive
        }
    }

    fn icon_pixmap(&self) -> Vec<Icon> {
        let Some(reading) = &self.reading else {
            return vec![];
        };
        let index = usize::from(reading.level) + 101 * usize::from(reading.charging);
        let start = index * ICON_SIZE;
        vec![Icon {
            width: 32,
            height: 32,
            data: ICONS[start..start + ICON_SIZE].to_vec(),
        }]
    }

    fn tool_tip(&self) -> ToolTip {
        let description = self.reading.as_ref().map_or_else(
            || "Waiting for device".into(),
            |r| {
                format!(
                    "{}%{}",
                    r.level,
                    if r.charging { " (charging)" } else { "" }
                )
            },
        );
        ToolTip {
            title: self.title(),
            description,
            ..Default::default()
        }
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            StandardItem {
                label: "Exit Battery Viewer".into(),
                activate: Box::new(|tray: &mut Self, _| {
                    if let Some(exit) = tray.exit.take() {
                        let _ = exit.send(());
                    }
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}
