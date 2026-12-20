# NetDeck

NetDeck is a Ratatui terminal interface for NetworkManager Wi-Fi and VPN connections and BlueZ Bluetooth devices.

## Features

- Discover nearby Wi-Fi networks and Bluetooth devices.
- Keep saved/connected entries separate from nearby unsaved entries.
- Keep saved Wi-Fi profiles in Saved when disconnected, with a shortcut to reconnect them.
- Connect and disconnect Wi-Fi and Bluetooth devices.
- Prompt for a password when connecting to secured Wi-Fi.
- Pair Bluetooth devices.
- Start/stop Bluetooth discovery independently of refresh.
- Confirm before forgetting Wi-Fi profiles or removing paired Bluetooth devices.
- Rename saved Wi-Fi profiles, update their saved passwords, and toggle auto-connect.
- Enable WPA2 security on a saved Wi-Fi profile.
- Create a saved Wi-Fi profile by connecting to a nearby secured network, and copy selected network addresses to the clipboard.
- Trust or untrust paired Bluetooth devices.
- Toggle Wi-Fi and Bluetooth radios independently or together with airplane mode.
- Inspect address, connection state, security, Wi-Fi frequency, IPv4 address, gateway, and DNS.
- View Wi-Fi signal graphs and Bluetooth RSSI/battery information when the device reports it.
- Filter and sort devices; periodically refresh on a configurable interval.
- Configure the default page, monochrome display, and common key bindings.
- Select a specific Wi-Fi adapter or Bluetooth controller through settings.
- Review recent action results and errors during the current session.
- Connect to hidden Wi-Fi networks.
- Create saved Wi-Fi profiles and start NetworkManager hotspots that share the system's current default internet connection (for example Ethernet while the hotspot uses Wi-Fi).
- Configure custom OpenVPN profiles, import OpenVPN or WireGuard configuration files, and rename VPN profiles.
- Connect and disconnect saved VPN profiles.
- Toggle the saved Wi-Fi hotspot on and off and view its saved password while active.
- Reveal a saved Wi-Fi password while its network is connected.
- Measure latency, download, and upload speed over the selected connected Wi-Fi interface.
- Open an in-app shortcut keymap with `?`.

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
- `curl` for the Wi-Fi speed test; `wl-copy`, `xclip`, or `xsel` for clipboard copying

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

- `Tab`: cycle between Wi-Fi, Bluetooth, and VPN
- `↑` / `↓` or `j` / `k`: select a network or device
- `PageUp` / `PageDown`: scroll the details pane
- `c`: connect (prompts for a password on secured Wi-Fi)
- `d`: disconnect
- `f`: forget a saved Wi-Fi profile or remove a paired Bluetooth device
- `n`: rename a saved Wi-Fi profile
- `w`: change a saved Wi-Fi password
- `g`: enable WPA2 security on a saved Wi-Fi profile
- `a`: toggle Wi-Fi auto-connect
- `p`: pair the selected Bluetooth device
- `t`: toggle Bluetooth trust
- `W` / `B`: toggle Wi-Fi / Bluetooth radio
- `A`: toggle airplane mode
- `/`: filter devices; `s`: toggle name / signal sorting
- `r`: rescan / refresh
- `S`: start / stop Bluetooth scanning
- `h`: connect to a hidden Wi-Fi network
- `P`: create a saved profile for the selected nearby Wi-Fi network
- `o`: start or stop a NetworkManager hotspot; clients use the system's current default internet route
- `V` on the VPN page: create a custom OpenVPN profile (NetworkManager OpenVPN plugin required)
- `I` on the VPN page: import an OpenVPN or WireGuard configuration file
- `n` on the VPN page: rename the selected VPN profile
- `y`: copy the selected network address to the clipboard (requires `wl-copy`, `xclip`, or `xsel`)
- `v`: show the password for the selected connected, saved Wi-Fi network
- `e`: test latency, download, and upload speed over the selected connected Wi-Fi interface
- `?`: show the shortcut keymap
- `H`: show recent connection actions and errors
- `q`: quit

Saved or connected entries appear separately from nearby devices, including saved Wi-Fi profiles that are currently out of range. The UI runs scans and connection actions in the background. `Tab` changes pages without waiting for a scan. Unsupported details such as Bluetooth RSSI or battery are shown as unavailable instead of being inferred.

## Settings

Set these environment variables before `cargo run`:

- `NETDECK_PAGE=wifi|bluetooth|vpn`: initial page (default `wifi`).
- `NETDECK_REFRESH_SECS=30`: periodic auto-refresh interval for the current page; `0` disables it. Wi-Fi refreshes rescan, while Bluetooth discovery is explicitly controlled with `S`.
- `NETDECK_MONOCHROME=1`: use a monochrome selection style.
- `NETDECK_WIFI_DEVICE=wlan0`: use a specific Wi-Fi interface.
- `NETDECK_BT_CONTROLLER=AA:BB:CC:DD:EE:FF`: select a specific Bluetooth controller.
- `NETDECK_KEY_CONNECT`, `NETDECK_KEY_DISCONNECT`, `NETDECK_KEY_REFRESH`, `NETDECK_KEY_FILTER`, `NETDECK_KEY_SORT`, `NETDECK_KEY_QUIT`, `NETDECK_KEY_FORGET`, `NETDECK_KEY_PAIR`, `NETDECK_KEY_RENAME`, `NETDECK_KEY_PASSWORD`, `NETDECK_KEY_SECURE_PROFILE`, `NETDECK_KEY_AUTOCONNECT`, `NETDECK_KEY_TRUST`, `NETDECK_KEY_WIFI_RADIO`, `NETDECK_KEY_BLUETOOTH_RADIO`, `NETDECK_KEY_AIRPLANE`, `NETDECK_KEY_BLUETOOTH_SCAN`, `NETDECK_KEY_HIDDEN`, `NETDECK_KEY_HISTORY`, `NETDECK_KEY_SAVE_PROFILE`, `NETDECK_KEY_HOTSPOT`, `NETDECK_KEY_SHOW_PASSWORD`, `NETDECK_KEY_SPEED_TEST`, `NETDECK_KEY_VPN_ADD`, `NETDECK_KEY_VPN_IMPORT`, `NETDECK_KEY_COPY_ADDRESS`, `NETDECK_KEY_HELP`: set single-character shortcuts. Conflicts with another configured shortcut fall back to an available key.

Wi-Fi secrets are passed to `nmcli --ask` over stdin, not included in command arguments. Password replacement stages a temporary profile and keeps the old profile as a rollback until the new password connects successfully. Action history is session-only.
