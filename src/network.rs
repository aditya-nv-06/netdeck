use crate::model::{Network, Page};
use anyhow::{Context, Result};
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
        "NAME,TYPE,802-11-wireless.ssid,connection.autoconnect",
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
    let saved: Vec<(String, String, bool)> = known
        .lines()
        .filter_map(|l| {
            let f = fields(l);
            if f.get(1).is_some_and(|v| v == "802-11-wireless") {
                Some((
                    f.first()?.clone(),
                    f.get(2)?.clone(),
                    f.get(3).is_some_and(|v| v == "yes"),
                ))
            } else {
                None
            }
        })
        .collect();
    let mut list = Vec::new();
    for line in raw.lines() {
        let f = fields(line);
        if f.len() < 8 || f[1].is_empty() {
            continue;
        }
        let profiles: Vec<&(String, String, bool)> =
            saved.iter().filter(|(_, ssid, _)| ssid == &f[1]).collect();
        let rows = if profiles.is_empty() {
            vec![None]
        } else {
            profiles.into_iter().map(Some).collect()
        };
        for profile in rows {
            let id = profile.map(|p| p.0.clone());
            let active_profile = id.as_ref().is_some_and(|pid| {
                active_profiles
                    .lines()
                    .any(|line| fields(line).first() == Some(pid))
            });
            let adapter = std::env::var("NETDECK_WIFI_DEVICE").unwrap_or_default();
            let duplicate = saved.iter().filter(|(_, ssid, _)| ssid == &f[1]).count() > 1;
            let display = match profile {
                Some(profile) if duplicate => format!("{} ({})", f[1], profile.0),
                _ => f[1].clone(),
            };
            list.push(Network {
                name: display,
                ssid: f[1].clone(),
                adapter,
                address: f[2].clone(),
                channel: f[3].clone(),
                frequency: f[4].clone(),
                rate: f[5].clone(),
                signal: f[6].clone(),
                security: f[7].clone(),
                active: active_profile
                    || (f[0] == "*"
                        && (profile.is_none()
                            || id.as_ref().is_some_and(|pid| {
                                active_profiles
                                    .lines()
                                    .any(|line| fields(line).first() == Some(pid))
                            }))),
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
    for (id, ssid, autoconnect) in &saved {
        if !list.iter().any(|n| n.profile.as_ref() == Some(id)) {
            let display = if saved
                .iter()
                .filter(|(_, saved_ssid, _)| saved_ssid == ssid)
                .count()
                > 1
            {
                format!("{ssid} ({id})")
            } else {
                ssid.clone()
            };
            list.push(Network {
                name: display,
                ssid: ssid.clone(),
                adapter: std::env::var("NETDECK_WIFI_DEVICE").unwrap_or_default(),
                address: "Not in range".into(),
                signal: "0".into(),
                security: "Saved profile".into(),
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
                active: active_profiles
                    .lines()
                    .any(|line| fields(line).first() == Some(id)),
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
        _ => return None,
    };
    Some(std::mem::take(&mut a))
}
