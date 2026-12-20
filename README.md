# NetDeck

NetDeck is a terminal interface for managing NetworkManager Wi-Fi and VPN connections and BlueZ Bluetooth devices. It is built with Ratatui and keeps discovery, connection actions, and device details in one keyboard-driven interface.

## What it can do

- Find nearby Wi-Fi networks and Bluetooth devices, and keep saved or connected entries distinct from nearby devices.
- Connect and disconnect Wi-Fi, Bluetooth, and saved VPN connections. Secured Wi-Fi prompts for its password.
- Manage saved Wi-Fi profiles: reconnect, rename, change the saved password, enable WPA2, and toggle auto-connect.
- Create profiles for nearby or hidden Wi-Fi networks, start a NetworkManager hotspot, and reveal a connected profile's saved password.
- Pair and trust Bluetooth devices, and start or stop Bluetooth discovery independently of page refresh.
- Create OpenVPN profiles and import OpenVPN or WireGuard configuration files. VPN support depends on the relevant NetworkManager VPN plugin being installed.
- Toggle Wi-Fi and Bluetooth radios independently or together with airplane mode.
- Inspect connection state and available network details, filter and sort results, and review action history for the current session.
- View signal and device telemetry when reported; unavailable values are not guessed.
- Copy network addresses and run a latency/download/upload test over the selected connected Wi-Fi interface.

## Requirements

- Linux with a running NetworkManager service and `nmcli` for Wi-Fi and VPN management.
- BlueZ and `bluetoothctl` for Bluetooth features.
- `curl` for the speed test.
- One of `wl-copy`, `xclip`, or `xsel` for copying addresses to the clipboard.
- NetworkManager's OpenVPN or WireGuard plugin for the corresponding VPN operations.
- Rust and Cargo only when building from source.

NetDeck invokes the system's NetworkManager and BlueZ command-line tools. Some actions may require the permissions normally needed to manage connections on your system.

## Install and run

Install the latest published version from crates.io:

```sh
cargo install netdeck
netdeck
```

To build and run from a source checkout:

```sh
cargo run --release
```

The terminal UI opens on the Wi-Fi page. Use `Tab` to move between Wi-Fi, Bluetooth, and VPN. Press `?` inside the app to see the active shortcuts.

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| `Tab` | Cycle Wi-Fi, Bluetooth, and VPN pages |
| `Up` / `Down`, `j` / `k` | Select an entry |
| `PageUp` / `PageDown` | Scroll details |
| `c` / `d` | Connect / disconnect |
| `r` | Rescan or refresh the current page |
| `/` | Filter entries |
| `s` | Switch between name and signal sorting |
| `f` | Forget a saved Wi-Fi profile or remove a paired Bluetooth device |
| `n` | Rename a saved Wi-Fi or VPN profile |
| `w` / `g` / `a` | Change Wi-Fi password / enable WPA2 / toggle auto-connect |
| `p` / `t` / `S` | Pair / toggle Bluetooth trust / toggle Bluetooth scanning |
| `W` / `B` / `A` | Toggle Wi-Fi / Bluetooth / airplane mode |
| `h` / `P` / `o` | Connect to hidden Wi-Fi / save a nearby profile / toggle hotspot |
| `V` / `I` on VPN page | Create an OpenVPN profile / import a VPN configuration |
| `y` / `v` / `e` | Copy address / show saved Wi-Fi password / run speed test |
| `H` / `?` / `q` | Action history / help / quit |

Actions that remove devices or profiles ask for confirmation. Wi-Fi password changes keep the previous profile available for rollback until the replacement connects. Wi-Fi credentials are passed to `nmcli --ask` through standard input rather than command-line arguments. Action history is kept only for the current session.

## Configuration

Set environment variables before starting NetDeck. For example:

```sh
NETDECK_PAGE=vpn NETDECK_REFRESH_SECS=0 netdeck
```

| Variable | Description |
| --- | --- |
| `NETDECK_PAGE` | Initial page: `wifi` (default), `bluetooth`, or `vpn`. |
| `NETDECK_REFRESH_SECS` | Refresh interval in seconds (default `30`); set to `0` to disable periodic refresh. Bluetooth scanning is controlled separately with `S`. |
| `NETDECK_MONOCHROME` | Set to `1` or `true` for monochrome selection styling. |
| `NETDECK_WIFI_DEVICE` | Use a specific Wi-Fi interface, for example `wlan0`. |
| `NETDECK_BT_CONTROLLER` | Use a specific Bluetooth controller by address. |
| `NETDECK_KEY_CONNECT`, `NETDECK_KEY_DISCONNECT`, `NETDECK_KEY_REFRESH`, `NETDECK_KEY_FILTER`, `NETDECK_KEY_SORT`, `NETDECK_KEY_QUIT` | Override the main navigation/action keys with single characters. |
| `NETDECK_KEY_FORGET`, `NETDECK_KEY_PAIR`, `NETDECK_KEY_RENAME`, `NETDECK_KEY_PASSWORD`, `NETDECK_KEY_SECURE_PROFILE`, `NETDECK_KEY_AUTOCONNECT`, `NETDECK_KEY_TRUST` | Override profile and Bluetooth action keys. |
| `NETDECK_KEY_WIFI_RADIO`, `NETDECK_KEY_BLUETOOTH_RADIO`, `NETDECK_KEY_AIRPLANE`, `NETDECK_KEY_BLUETOOTH_SCAN`, `NETDECK_KEY_HIDDEN`, `NETDECK_KEY_HISTORY` | Override radio, discovery, hidden-network, and history keys. |
| `NETDECK_KEY_SAVE_PROFILE`, `NETDECK_KEY_HOTSPOT`, `NETDECK_KEY_SHOW_PASSWORD`, `NETDECK_KEY_SPEED_TEST`, `NETDECK_KEY_VPN_ADD`, `NETDECK_KEY_VPN_IMPORT`, `NETDECK_KEY_COPY_ADDRESS`, `NETDECK_KEY_HELP` | Override profile, hotspot, utility, VPN, and help keys. |

If configured shortcuts conflict, NetDeck falls back to an available key.

## License

NetDeck is licensed under Apache-2.0. See [LICENSE](LICENSE).
