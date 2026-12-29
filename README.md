# Razer Battery Tray

Shows a Razer device’s battery level and charging status in the Linux system tray.

## Installation

Install [OpenRazer](https://openrazer.github.io/) and make sure its daemon is running. Download the [Linux x86-64 release](https://github.com/jagunlimited81/RazerBatteryTrayRust/releases/latest), extract it, and run `install -Dm755 razer-battery-tray ~/.local/bin/razer-battery-tray` from the extracted directory. Make sure `~/.local/bin` is on your `PATH`.

**Supported desktops** include KDE Plasma, Xfce 4.16+ with the [Status Tray plugin](https://www.xfce.org/about/tour416), and GNOME with the [AppIndicator extension](https://extensions.gnome.org/extension/615/appindicator-support/). Other desktops need a StatusNotifierItem tray.

## Usage

```sh
razer-battery-tray --list
razer-battery-tray "Viper Ultimate"
```

Enter all or part of a device name. The tray monitors the first battery-powered match, ignoring case. For wireless and USB charging, use a name common to both modes and leave `-q` off so the tray reconnects automatically.

| Option | Effect |
| --- | --- |
| `-l`, `--list` | List battery-powered devices |
| `-a`, `--list-all` | List all OpenRazer devices |
| `-p`, `--parsable` | Print only names with `-l` or `-a` |
| `-q`, `--quit-on-disconnect` | Exit if the device is unavailable |
| `-h`, `--help` | Show help |
| `-V`, `--version` | Show the version |

Rust port of [HoroTW/RazerBatteryTray](https://github.com/HoroTW/RazerBatteryTray) · [GPLv3](LICENSE)
