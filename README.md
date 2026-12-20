# NetDeck

NetDeck is a Ratatui terminal interface for NetworkManager Wi-Fi and BlueZ Bluetooth devices.

## Features

- Discover nearby Wi-Fi networks and Bluetooth devices.
- Keep saved/connected entries separate from nearby unsaved entries.
- Connect and disconnect Wi-Fi and Bluetooth devices.
- Prompt for a password when connecting to secured Wi-Fi.
- Pair Bluetooth devices.
- Start/stop Bluetooth discovery independently of refresh.
- Confirm before forgetting Wi-Fi profiles or removing paired Bluetooth devices.
- Rename saved Wi-Fi profiles, update their saved passwords, and toggle auto-connect.
- Trust or untrust paired Bluetooth devices.
- Toggle Wi-Fi and Bluetooth radios independently or together with airplane mode.
- Inspect address, connection state, security, Wi-Fi frequency, IPv4 address, gateway, and DNS.
- View Wi-Fi signal graphs and Bluetooth RSSI/battery information when the device reports it.
- Filter and sort devices; periodically refresh on a configurable interval.
- Configure the default page, monochrome display, and common key bindings.
- Select a specific Wi-Fi adapter or Bluetooth controller through settings.
- Review recent action results and errors during the current session.
- Connect to hidden Wi-Fi networks.

## Code layout

- `src/main.rs`: terminal setup and keyboard event loop.
- `src/app.rs`: application state and background operation handling.
- `src/network.rs`: `nmcli` / `bluetoothctl` integration and network discovery.
- `src/model.rs`: shared Wi-Fi/Bluetooth data types.
- `src/ui.rs`: Ratatui layout and rendering.

## Requirements

- Rust and Cargo
- NetworkManager with `nmcli`
- BlueZ with `bluetoothctl` for Bluetooth controls
- A running, accessible NetworkManager and Bluetooth service

## Run

Install the published CLI with:

```sh
cargo install netdeck
```

Then start it with:

```sh
netdeck
```

To install a local checkout while developing, run `cargo install --path .`.

Alternatively, run from the project directory:

```sh
cargo run
```

## Controls

- `Tab`: switch between Wi-Fi and Bluetooth
- `↑` / `↓` or `j` / `k`: select a network or device
- `PageUp` / `PageDown`: scroll the details pane
- `c`: connect (prompts for a password on secured Wi-Fi)
- `d`: disconnect
- `f`: forget a saved Wi-Fi profile or remove a paired Bluetooth device
- `n`: rename a saved Wi-Fi profile
- `w`: change a saved Wi-Fi password
- `a`: toggle Wi-Fi auto-connect
- `p`: pair the selected Bluetooth device
- `t`: toggle Bluetooth trust
- `W` / `B`: toggle Wi-Fi / Bluetooth radio
- `A`: toggle airplane mode
- `/`: filter devices; `s`: toggle name / signal sorting
- `r`: rescan / refresh
- `S`: start / stop Bluetooth scanning
- `h`: connect to a hidden Wi-Fi network
- `H`: show recent connection actions and errors
- `q`: quit

Saved or connected entries appear separately from nearby devices, including saved Wi-Fi profiles that are currently out of range. The UI runs scans and connection actions in the background. `Tab` changes pages without waiting for a scan. Unsupported details such as Bluetooth RSSI or battery are shown as unavailable instead of being inferred.

## Settings

Set these environment variables before `cargo run`:

- `NETDECK_PAGE=wifi|bluetooth`: initial page (default `wifi`).
- `NETDECK_REFRESH_SECS=30`: periodic auto-refresh interval for the current page; `0` disables it. Wi-Fi refreshes rescan, while Bluetooth discovery is explicitly controlled with `S`.
- `NETDECK_MONOCHROME=1`: use a monochrome selection style.
- `NETDECK_WIFI_DEVICE=wlan0`: use a specific Wi-Fi interface.
- `NETDECK_BT_CONTROLLER=AA:BB:CC:DD:EE:FF`: select a specific Bluetooth controller.
- `NETDECK_KEY_CONNECT`, `NETDECK_KEY_DISCONNECT`, `NETDECK_KEY_REFRESH`, `NETDECK_KEY_FILTER`, `NETDECK_KEY_SORT`, `NETDECK_KEY_QUIT`: set single-character shortcuts. Conflicts with built-in action keys or another configured shortcut fall back to an available default.

Wi-Fi secrets are passed to `nmcli --ask` over stdin, not included in command arguments. Password replacement stages a temporary profile and keeps the old profile as a rollback until the new password connects successfully. Action history is session-only.
