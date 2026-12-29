# Razer Battery Tray

A Rust port of RazerBatteryTray for Linux desktops with a StatusNotifierItem host such as KDE Plasma. It reads OpenRazer over the session bus and embeds the original 202 battery icons. The executable needs a running OpenRazer daemon and a desktop session. Building requires Rust and Cargo.

## Build and run

```sh
cargo build --release --locked
./target/release/razer-battery-tray --list
./target/release/razer-battery-tray 'Razer Viper Ultimate'
```

The first battery-powered device whose name contains the supplied text wins. Matching ignores case. Use `--list-all` to include devices without batteries and `--parsable` to print only names. The tray menu has an Exit action.

The app reads immediately and then every 30 seconds. A sudden drop from at least 5% to zero while unplugged needs one more reading to confirm. When the device is unavailable, the tray becomes passive and discovery runs every five seconds. Use `--quit-on-disconnect` to exit instead.

## KDE autostart

Install with `cargo install --path . --locked`. In System Settings under Autostart, replace the Python launcher with the Rust executable. Use the absolute path to the installed binary and quote the device name. For the default Cargo installation on this machine the desktop entry uses

```ini
Exec=/home/jagun/.cargo/bin/razer-battery-tray "Razer Viper Ultimate"
```

## Maintenance

Keep Cargo.lock with the source. From the project directory, update compatible dependencies, check RustSec advisories with cargo-audit, run tests and reinstall.

```sh
cargo update
cargo audit
cargo test --locked
cargo install --path . --locked --force
```

Review any advisories before installing. Restart the tray to use the new executable. Update OpenRazer through the system package manager.
