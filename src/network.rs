use crate::model::{Network, Page};
use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet};
use std::io::Write;
use std::process::{Command, Stdio};

pub fn run(args: &[&str]) -> Result<String> {
    let Some(program) = args.first() else {
        anyhow::bail!("empty command");
    };
    let output = Command::new(program)
        .args(&args[1..])
        .output()
        .with_context(|| format!("Could not run {}. Is it installed?", args[0]))?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        anyhow::bail!(
            "{}",
            if err.is_empty() {
                format!("{} exited with {}", args[0], output.status)
            } else {
                err
            }
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn fields(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut escaped = false;
    for c in line.chars() {
        if escaped {
            cur.push(c);
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == ':' {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    if escaped {
        cur.push('\\');
    }
    out.push(cur);
    out
}

pub fn wifi_list(scan: bool) -> Result<Vec<Network>> {
    // Rescan first so newly visible access points appear in the list.
    if scan {
        let mut args = vec![
            "nmcli".to_string(),
            "device".into(),
            "wifi".into(),
            "rescan".into(),
        ];
        if let Ok(device) = std::env::var("NETDECK_WIFI_DEVICE")
            && !device.trim().is_empty()
        {
            args.extend(["ifname".into(), device]);
        }
        let _ = run_owned(&args);
    }
    let list_args = vec![
        "nmcli",
        "-t",
        "-f",
        "IN-USE,SSID,BSSID,CHAN,FREQ,RATE,SIGNAL,SECURITY",
        "device",
        "wifi",
        "list",
    ];
    let mut list_args: Vec<String> = list_args.into_iter().map(str::to_owned).collect();
    if let Ok(device) = std::env::var("NETDECK_WIFI_DEVICE")
        && !device.trim().is_empty()
    {
        list_args.extend(["ifname".into(), device]);
    }
    let raw = run_owned(&list_args)?;
    let known = run(&[
        "nmcli",
        "-t",
        "-f",
        "NAME,TYPE,802-11-wireless.ssid,connection.autoconnect,802-11-wireless.mode",
        "connection",
        "show",
    ])
    .unwrap_or_default();
    let active_profiles = run(&[
        "nmcli",
        "-t",
        "-f",
        "NAME",
        "connection",
        "show",
        "--active",
    ])
    .unwrap_or_default();
    let saved: Vec<(String, String, bool, bool)> = known
        .lines()
        .filter_map(|l| {
            let f = fields(l);
            if f.get(1).is_some_and(|v| v == "802-11-wireless") {
                Some((
                    f.first()?.clone(),
                    f.get(2)?.clone(),
                    f.get(3).is_some_and(|v| v == "yes"),
                    f.get(4).is_some_and(|v| v == "ap"),
                ))
            } else {
                None
            }
        })
        .collect();
    let active_profiles: HashSet<String> = active_profiles
        .lines()
        .filter_map(|line| fields(line).into_iter().next())
        .collect();
    let mut saved_by_ssid: HashMap<&str, Vec<&(String, String, bool, bool)>> = HashMap::new();
    for profile in &saved {
        saved_by_ssid.entry(&profile.1).or_default().push(profile);
    }
    let adapter = std::env::var("NETDECK_WIFI_DEVICE").unwrap_or_default();
    let mut list = Vec::new();
    let mut listed_profiles = HashSet::new();
    for line in raw.lines() {
        let f = fields(line);
        if f.len() < 8 || f[1].is_empty() {
            continue;
        }
        let profiles = saved_by_ssid
            .get(f[1].as_str())
            .map_or(&[][..], Vec::as_slice);
        for profile in profiles
            .iter()
            .copied()
            .map(Some)
            .chain((profiles.is_empty()).then_some(None))
        {
            let id = profile.map(|p| p.0.clone());
            let active_profile = id.as_ref().is_some_and(|pid| active_profiles.contains(pid));
            let duplicate = profiles.len() > 1;
            let display = match profile {
                Some(profile) if duplicate => format!("{} ({})", f[1], profile.0),
                _ => f[1].clone(),
            };
            if let Some(id) = &id {
                listed_profiles.insert(id.clone());
            }
            list.push(Network {
                name: display,
                ssid: f[1].clone(),
                adapter: adapter.clone(),
                address: f[2].clone(),
                channel: f[3].clone(),
                frequency: f[4].clone(),
                rate: f[5].clone(),
                signal: f[6].clone(),
                security: if profile.is_some_and(|p| p.3) {
                    "Hotspot".into()
                } else {
                    f[7].clone()
                },
                active: active_profile
                    || (f[0] == "*"
                        && (profile.is_none()
                            || id.as_ref().is_some_and(|pid| active_profiles.contains(pid)))),
                saved: profile.is_some() || f[0] == "*",
                profile: id,
                ipv4: String::new(),
                gateway: String::new(),
                dns: String::new(),
                rssi: None,
                battery: None,
                trusted: false,
                autoconnect: profile.is_some_and(|p| p.2),
            });
        }
    }
    for (id, ssid, autoconnect, is_hotspot) in &saved {
        if !listed_profiles.contains(id) {
            let duplicate = saved_by_ssid
                .get(ssid.as_str())
                .is_some_and(|profiles| profiles.len() > 1);
            let display = if duplicate {
                format!("{ssid} ({id})")
            } else {
                ssid.clone()
            };
            list.push(Network {
                name: display,
                ssid: ssid.clone(),
                adapter: adapter.clone(),
                address: "Not in range".into(),
                signal: "0".into(),
                security: if *is_hotspot {
                    "Hotspot".into()
                } else {
                    "Saved profile".into()
                },
                channel: "—".into(),
                rate: "—".into(),
                frequency: "—".into(),
                ipv4: String::new(),
                gateway: String::new(),
                dns: String::new(),
                rssi: None,
                battery: None,
                trusted: false,
                autoconnect: *autoconnect,
                active: active_profiles.contains(id),
                saved: true,
                profile: Some(id.clone()),
            });
        }
    }
    list.sort_by(|a, b| {
        b.active.cmp(&a.active).then_with(|| {
            b.signal
                .parse::<u8>()
                .unwrap_or(0)
                .cmp(&a.signal.parse::<u8>().unwrap_or(0))
        })
    });
    let requested_device = std::env::var("NETDECK_WIFI_DEVICE")
        .ok()
        .filter(|d| !d.trim().is_empty());
    if let Ok(devices) = run(&["nmcli", "-t", "-f", "DEVICE,TYPE,STATE", "device", "status"])
        && let Some(device) = devices.lines().find_map(|line| {
            let f = fields(line);
            if f.get(1).is_some_and(|t| t == "wifi")
                && f.get(2).is_some_and(|s| s == "connected")
                && requested_device
                    .as_ref()
                    .is_none_or(|requested| f.first() == Some(requested))
            {
                f.first().cloned()
            } else {
                None
            }
        })
        && let Ok(detail) = run(&[
            "nmcli",
            "-t",
            "-f",
            "IP4.ADDRESS,IP4.GATEWAY,IP4.DNS",
            "device",
            "show",
            &device,
        ])
    {
        let mut address = Vec::new();
        let mut gateway = String::new();
        let mut dns = Vec::new();
        for line in detail.lines() {
            let f = fields(line);
            if f.len() < 2 {
                continue;
            }
            let val = f[1].clone();
            if f[0].starts_with("IP4.ADDRESS") {
                address.push(val)
            } else if f[0] == "IP4.GATEWAY" {
                gateway = val
            } else if f[0].starts_with("IP4.DNS") {
                dns.push(val)
            }
        }
        if let Some(active) = list.iter_mut().find(|n| n.active) {
            active.adapter = device;
            active.ipv4 = address.join(", ");
            active.gateway = gateway;
            active.dns = dns.join(", ");
        }
    }
    Ok(list)
}

pub fn vpn_list() -> Result<Vec<Network>> {
    let known = run(&["nmcli", "-t", "-f", "NAME,TYPE", "connection", "show"])?;
    let active = run(&[
        "nmcli",
        "-t",
        "-f",
        "NAME",
        "connection",
        "show",
        "--active",
    ])
    .unwrap_or_default();
    Ok(known
        .lines()
        .filter_map(|line| {
            let f = fields(line);
            (f.get(1)
                .is_some_and(|kind| kind == "vpn" || kind == "wireguard"))
            .then(|| Network {
                name: f[0].clone(),
                ssid: String::new(),
                adapter: String::new(),
                address: "NetworkManager VPN".into(),
                signal: "—".into(),
                security: f[1].clone(),
                channel: "—".into(),
                rate: "—".into(),
                frequency: "—".into(),
                ipv4: String::new(),
                gateway: String::new(),
                dns: String::new(),
                rssi: None,
                battery: None,
                trusted: false,
                autoconnect: false,
                active: active.lines().any(|l| fields(l).first() == Some(&f[0])),
                saved: true,
                profile: Some(f[0].clone()),
            })
        })
        .collect())
}

pub fn hotspot_profile(active_only: bool) -> Result<Option<String>> {
    let args = if active_only {
        vec![
            "nmcli",
            "-t",
            "-f",
            "NAME,TYPE,802-11-wireless.mode",
            "connection",
            "show",
            "--active",
        ]
    } else {
        vec![
            "nmcli",
            "-t",
            "-f",
            "NAME,TYPE,802-11-wireless.mode",
            "connection",
            "show",
        ]
    };
    Ok(run(&args)?.lines().find_map(|line| {
        let f = fields(line);
        (f.get(1).is_some_and(|kind| kind == "802-11-wireless")
            && f.get(2).is_some_and(|mode| mode == "ap"))
        .then(|| f[0].clone())
    }))
}

pub fn import_vpn_args(kind: &str, path: &str) -> Result<Vec<String>> {
    let import_type = match kind.trim().to_ascii_lowercase().as_str() {
        "openvpn" => "openvpn",
        "wireguard" => "wireguard",
        _ => anyhow::bail!("Choose openvpn or wireguard"),
    };
    Ok(vec![
        "nmcli".into(),
        "connection".into(),
        "import".into(),
        "type".into(),
        import_type.into(),
        "file".into(),
        path.into(),
    ])
}

pub fn copy_address(address: &str) -> Result<()> {
    for (program, args) in [
        ("wl-copy", vec![]),
        ("xclip", vec!["-selection", "clipboard"]),
        ("xsel", vec!["--clipboard", "--input"]),
    ] {
        if Command::new(program).arg("--version").output().is_ok() {
            let mut child = Command::new(program)
                .args(args)
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::piped())
                .spawn()?;
            if let Some(mut stdin) = child.stdin.take() {
                stdin.write_all(address.as_bytes())?;
            }
            let output = child.wait_with_output()?;
            if output.status.success() {
                return Ok(());
            }
            anyhow::bail!(
                "{program}: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
        }
    }
    anyhow::bail!("Clipboard utility not found (install wl-copy, xclip, or xsel)")
}

pub fn wifi_password(profile: &str) -> Result<String> {
    let value = run(&[
        "nmcli",
        "--show-secrets",
        "-g",
        "802-11-wireless-security.psk",
        "connection",
        "show",
        "id",
        profile,
    ])?;
    let value = value.trim();
    if value.is_empty() {
        anyhow::bail!("No saved password for this profile")
    }
    Ok(value.to_owned())
}

pub fn wifi_speed_test(interface: &str) -> Result<String> {
    let latency = curl_measure(
        interface,
        "--write-out",
        "%{time_starttransfer}",
        "https://speed.cloudflare.com/__down?bytes=0",
        None,
    )?;
    let download = curl_measure(
        interface,
        "--write-out",
        "%{speed_download}",
        "https://speed.cloudflare.com/__down?bytes=10000000",
        None,
    )?;
    let upload_body = vec![b'x'; 1_000_000];
    let upload = curl_measure(
        interface,
        "--write-out",
        "%{speed_upload}",
        "https://speed.cloudflare.com/__up",
        Some(&upload_body),
    )?;
    let latency_ms = latency.parse::<f64>().context("Could not read latency")? * 1000.0;
    let download_mbps = download
        .parse::<f64>()
        .context("Could not read download speed")?
        * 8.0
        / 1_000_000.0;
    let upload_mbps = upload
        .parse::<f64>()
        .context("Could not read upload speed")?
        * 8.0
        / 1_000_000.0;
    Ok(format!(
        "Latency {:.0} ms · Download {:.1} Mbps · Upload {:.1} Mbps",
        latency_ms, download_mbps, upload_mbps
    ))
}

fn curl_measure(
    interface: &str,
    write_out: &str,
    format: &str,
    url: &str,
    body: Option<&[u8]>,
) -> Result<String> {
    let mut command = Command::new("curl");
    command.args([
        "--fail",
        "--silent",
        "--show-error",
        "--location",
        "--max-time",
        "35",
        "--output",
        "/dev/null",
        write_out,
        format,
    ]);
    if !interface.trim().is_empty() {
        command.args(["--interface", interface]);
    }
    if body.is_some() {
        command.args(["--request", "POST", "--data-binary", "@-"]);
    }
    let mut child = command
        .arg(url)
        .stdin(if body.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .context("Could not run curl. Install curl to use the Wi-Fi speed test.")?;
    if let (Some(payload), Some(mut stdin)) = (body, child.stdin.take()) {
        stdin.write_all(payload)?;
    }
    let output = child.wait_with_output()?;
    if !output.status.success() {
        anyhow::bail!(
            "Speed test failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

pub fn bluetooth_list(scan: bool) -> Result<Vec<Network>> {
    select_bluetooth_controller()?;
    if scan {
        let _ = run(&["bluetoothctl", "scan", "on"]);
    }
    let raw = run(&["bluetoothctl", "devices"])?;
    let connected = run(&["bluetoothctl", "devices", "Connected"]).unwrap_or_default();
    let known = run(&["bluetoothctl", "devices", "Paired"]).unwrap_or_default();
    let mut list: Vec<Network> = raw
        .lines()
        .filter_map(|line| {
            let mut p = line.splitn(3, ' ');
            let _ = p.next();
            let address = p.next()?.to_owned();
            let name = p.next()?.to_owned();
            let active = connected.lines().any(|l| l.contains(&address));
            let saved = known.lines().any(|l| l.contains(&address));
            Some(Network {
                ssid: name.clone(),
                name,
                adapter: std::env::var("NETDECK_BT_CONTROLLER")
                    .unwrap_or_else(|_| "Default controller".into()),
                address,
                signal: "—".into(),
                security: if saved { "Paired" } else { "Not paired" }.into(),
                channel: "—".into(),
                rate: "—".into(),
                frequency: "—".into(),
                ipv4: String::new(),
                gateway: String::new(),
                dns: String::new(),
                rssi: None,
                battery: None,
                trusted: false,
                autoconnect: false,
                active,
                saved,
                profile: None,
            })
        })
        .collect();
    for device in &mut list {
        if let Ok(info) = run(&["bluetoothctl", "info", &device.address]) {
            for line in info.lines().map(str::trim) {
                if let Some(value) = line.strip_prefix("RSSI:") {
                    device.rssi = value.trim().parse().ok();
                }
                if let Some(value) = line.strip_prefix("Battery Percentage:") {
                    device.battery = Some(
                        value
                            .split_once('(')
                            .and_then(|(_, v)| v.split_once('%').map(|(n, _)| n.to_owned()))
                            .unwrap_or_else(|| value.trim().to_owned()),
                    );
                }
                if let Some(value) = line.strip_prefix("Trusted:") {
                    device.trusted = value.trim() == "yes";
                }
            }
        }
    }
    Ok(list)
}

pub fn run_owned(args: &[String]) -> Result<String> {
    if args.first().is_some_and(|arg| arg == "bluetoothctl") {
        select_bluetooth_controller()?;
    }
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    run(&refs)
}

pub fn run_with_secret(args: &[String], secret: &str) -> Result<String> {
    let Some(program) = args.first() else {
        anyhow::bail!("empty command");
    };
    let output = Command::new(program)
        .args(&args[1..])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("Could not run {program}"))?;
    let mut child = output;
    if let Some(mut stdin) = child.stdin.take() {
        let mut input = secret.as_bytes().to_vec();
        input.push(b'\n');
        if let Err(error) = stdin.write_all(&input) {
            drop(stdin);
            let _ = child.kill();
            let _ = child.wait();
            return Err(error.into());
        }
    }
    let output = child.wait_with_output()?;
    if !output.status.success() {
        let err = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        anyhow::bail!(
            "{}",
            if err.is_empty() {
                format!("{} exited with {}", args[0], output.status)
            } else {
                err
            }
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn wifi_connect_args(ssid: &str, hidden: bool) -> Vec<String> {
    let mut args = vec![
        "nmcli".into(),
        "--ask".into(),
        "device".into(),
        "wifi".into(),
        "connect".into(),
        ssid.into(),
    ];
    if let Ok(device) = std::env::var("NETDECK_WIFI_DEVICE")
        && !device.trim().is_empty()
    {
        args.extend(["ifname".into(), device]);
    }
    if hidden {
        args.extend(["hidden".into(), "yes".into()]);
    }
    args
}

pub fn update_wifi_profile_password(profile: &str, secret: &str) -> Result<String> {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let staged = format!("netdeck_staging_{}_{}", std::process::id(), nonce);
    let backup = format!("netdeck_backup_{}_{}", std::process::id(), nonce);
    run(&["nmcli", "connection", "clone", "id", profile, &staged])?;
    if let Err(error) = run(&[
        "nmcli",
        "connection",
        "modify",
        "id",
        &staged,
        "wifi-sec.key-mgmt",
        "wpa-psk",
    ]) {
        let _ = run(&["nmcli", "connection", "delete", "id", &staged]);
        return Err(error);
    }
    if let Err(error) = run(&[
        "nmcli",
        "connection",
        "modify",
        "id",
        &staged,
        "wifi-sec.psk",
        "",
    ]) {
        let _ = run(&["nmcli", "connection", "delete", "id", &staged]);
        return Err(error);
    }
    let up = vec![
        "nmcli".to_string(),
        "--ask".into(),
        "connection".into(),
        "up".into(),
        "id".into(),
        staged.clone(),
    ];
    let mut up = up;
    if let Ok(device) = std::env::var("NETDECK_WIFI_DEVICE")
        && !device.trim().is_empty()
    {
        up.extend(["ifname".into(), device]);
    }
    if let Err(error) = run_with_secret(&up, secret) {
        let _ = run(&["nmcli", "connection", "delete", "id", &staged]);
        return Err(error);
    }
    if let Err(error) = run(&[
        "nmcli",
        "connection",
        "modify",
        "id",
        profile,
        "connection.id",
        &backup,
    ]) {
        let _ = run(&["nmcli", "connection", "delete", "id", &staged]);
        return Err(error);
    }
    if let Err(error) = run(&[
        "nmcli",
        "connection",
        "modify",
        "id",
        &staged,
        "connection.id",
        profile,
    ]) {
        let _ = run(&[
            "nmcli",
            "connection",
            "modify",
            "id",
            &backup,
            "connection.id",
            profile,
        ]);
        let _ = run(&["nmcli", "connection", "delete", "id", &staged]);
        return Err(error);
    }
    let cleanup = run(&["nmcli", "connection", "delete", "id", &backup]);
    Ok(if cleanup.is_ok() {
        "Wi-Fi password updated".into()
    } else {
        "Wi-Fi password updated; old backup profile could not be removed".into()
    })
}

fn select_bluetooth_controller() -> Result<()> {
    if let Ok(controller) = std::env::var("NETDECK_BT_CONTROLLER")
        && !controller.trim().is_empty()
    {
        let _ = run(&["bluetoothctl", "select", &controller])?;
    }
    Ok(())
}

pub fn bluetooth_scanning() -> Result<bool> {
    select_bluetooth_controller()?;
    Ok(run(&["bluetoothctl", "show"])?
        .lines()
        .any(|line| line.trim().eq_ignore_ascii_case("Discovering: yes")))
}

pub fn wifi_radio() -> Result<bool> {
    Ok(run(&["nmcli", "-g", "WIFI", "radio"])?
        .trim()
        .eq_ignore_ascii_case("enabled"))
}
pub fn bluetooth_radio() -> Result<bool> {
    select_bluetooth_controller()?;
    let info = run(&["bluetoothctl", "show"])?;
    Ok(info
        .lines()
        .any(|line| line.trim().eq_ignore_ascii_case("Powered: yes")))
}
pub fn action_args(page: Page, key: char, n: &Network) -> Option<Vec<String>> {
    let mut a: Vec<String> = match (page, key) {
        (Page::Wifi, 'c') if n.saved => {
            let mut v = vec![
                "nmcli".into(),
                "connection".into(),
                "up".into(),
                "id".into(),
                n.profile.as_deref().unwrap_or(&n.name).into(),
            ];
            if let Ok(device) = std::env::var("NETDECK_WIFI_DEVICE")
                && !device.trim().is_empty()
            {
                v.extend(["ifname".into(), device]);
            }
            v
        }
        (Page::Wifi, 'c') => wifi_connect_args(&n.ssid, false),
        (Page::Wifi, 'd') => vec![
            "nmcli".into(),
            "connection".into(),
            "down".into(),
            n.profile.as_deref().unwrap_or(&n.name).into(),
        ],
        (Page::Wifi, 'f') if n.saved => vec![
            "nmcli".into(),
            "connection".into(),
            "delete".into(),
            "id".into(),
            n.profile.as_deref().unwrap_or(&n.name).into(),
        ],
        (Page::Bluetooth, 'c') => vec!["bluetoothctl".into(), "connect".into(), n.address.clone()],
        (Page::Bluetooth, 'd') => vec![
            "bluetoothctl".into(),
            "disconnect".into(),
            n.address.clone(),
        ],
        (Page::Bluetooth, 'f') if n.saved => {
            vec!["bluetoothctl".into(), "remove".into(), n.address.clone()]
        }
        (Page::Bluetooth, 'p') => vec!["bluetoothctl".into(), "pair".into(), n.address.clone()],
        (Page::Vpn, 'c') => vec![
            "nmcli".into(),
            "connection".into(),
            "up".into(),
            "id".into(),
            n.profile.as_deref().unwrap_or(&n.name).into(),
        ],
        (Page::Vpn, 'd') => vec![
            "nmcli".into(),
            "connection".into(),
            "down".into(),
            "id".into(),
            n.profile.as_deref().unwrap_or(&n.name).into(),
        ],
        (Page::Vpn, 'f') if n.saved => vec![
            "nmcli".into(),
            "connection".into(),
            "delete".into(),
            "id".into(),
            n.profile.as_deref().unwrap_or(&n.name).into(),
        ],
        _ => return None,
    };
    Some(std::mem::take(&mut a))
}
