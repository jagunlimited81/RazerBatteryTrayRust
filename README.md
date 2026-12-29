# Razer Battery Tray

Ported from [HoroTW/RazerBatteryTray](https://github.com/HoroTW/RazerBatteryTray) on 2026-12-29. The port replaces the Python client with Rust, uses D-Bus directly and embeds resized copies of the original icons. Distributed under GPLv3.

A Rust port of RazerBatteryTray for Linux desktops with a StatusNotifierItem host such as KDE Plasma. It reads OpenRazer over the session bus and embeds the original 202 battery icons. The executable needs a running OpenRazer daemon and a desktop session. Building requires Rust 1.89 or newer and Cargo. Rustup selects stable Rust with rustfmt and Clippy from rust-toolchain.toml.

## Build and run

```sh
cargo build --release --locked
./target/release/razer-battery-tray --list
./target/release/razer-battery-tray 'Razer Viper Ultimate'
```

The first battery-powered device whose name contains the supplied text wins. Matching ignores case. During monitoring, discovery logs devices it cannot inspect and continues to the next candidate. Use `--list-all` to include devices without batteries and `--parsable` to print only names. The tray menu has an Exit action.

The app reads immediately and then every 30 seconds. A sudden drop from at least 5% to zero while unplugged needs one more reading to confirm. When the device is unavailable, the tray becomes passive and discovery runs every five seconds. Use `--quit-on-disconnect` to exit instead.

## Switching between wireless and USB

Use a name shared by both modes, such as `Razer Viper Ultimate`, and leave `--quit-on-disconnect` off. You can unplug the dongle and plug in the mouse to charge, then switch back. The tray waits during the gap and checks for the mouse as soon as OpenRazer announces a device change. Regular polling continues if notifications are unavailable. The charging icon follows the state reported by OpenRazer.

## KDE autostart

Install with `cargo install --path . --locked`. In System Settings under Autostart, replace the Python launcher with the Rust executable. Use the absolute path to the installed binary and quote the device name. For the default Cargo installation on this machine the desktop entry uses

```ini
Exec=/home/jagun/.cargo/bin/razer-battery-tray "Razer Viper Ultimate"
```

## Maintenance

Run the same checks as CI before submitting changes.

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo build --locked --release
```

Use `cargo fmt --all` to apply formatting. Keep Cargo.lock with the source. From the project directory, update compatible dependencies, check RustSec advisories with cargo-audit, run tests and reinstall.

```sh
cargo update
cargo audit
cargo test --locked
cargo install --path . --locked --force
```

Review any advisories before installing. Restart the tray to use the new executable. Update OpenRazer through the system package manager.

## Releases

After updating the version in Cargo.toml and committing Cargo.lock, push a matching tag such as `v0.1.1`. GitHub Actions tests and builds the Linux x86-64 executable and publishes it with the matching source and SHA256SUMS. Download all three assets into one directory and run `sha256sum -c SHA256SUMS` before extracting the binary archive.
