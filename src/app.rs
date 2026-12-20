use crate::{
    model::{Network, Page},
    network::{
        action_args, bluetooth_list, bluetooth_scanning, run_owned, run_with_secret,
        update_wifi_profile_password, wifi_connect_args, wifi_list,
    },
};
use anyhow::Result;
use std::{
    sync::mpsc::{Receiver, Sender},
    thread,
    time::{Duration, Instant},
};

pub struct App {
    pub page: Page,
    pub networks: Vec<Network>,
    pub selected: usize,
    pub details_scroll: u16,
    pub message: String,
    pub input: Option<String>,
    pub input_title: String,
    pub input_for: Option<String>,
    pub input_action: Option<char>,
    pub should_quit: bool,
    pub filter: String,
    pub sort_by_name: bool,
    pub refresh_secs: u64,
    last_refresh: Instant,
    pub confirm: Option<(String, Vec<String>)>,
    pub wifi_radio: bool,
    pub bluetooth_radio: bool,
    pub bluetooth_scanning: bool,
    pub monochrome: bool,
    pub key_connect: char,
    pub key_disconnect: char,
    pub key_refresh: char,
    pub key_filter: char,
    pub key_sort: char,
    pub key_quit: char,
    pub history_open: bool,
    pub history: Vec<String>,
    worker_tx: Sender<WorkerResult>,
    worker_rx: Receiver<WorkerResult>,
    pending: bool,
}

struct WorkerResult {
    pub page: Page,
    pub message: String,
    pub networks: Result<Vec<Network>>,
    pub wifi_radio: bool,
    pub bluetooth_radio: bool,
    pub bluetooth_scanning: bool,
}

impl App {
    pub fn new() -> Self {
        let (worker_tx, worker_rx) = std::sync::mpsc::channel();
        let mut used = vec![
            'f', 'p', 'n', 'w', 'a', 't', 'W', 'B', 'A', 'j', 'k', 'h', 'H', 'S',
        ];
        let key_connect = reserve_key("NETDECK_KEY_CONNECT", 'c', &mut used);
        let key_disconnect = reserve_key("NETDECK_KEY_DISCONNECT", 'd', &mut used);
        let key_refresh = reserve_key("NETDECK_KEY_REFRESH", 'r', &mut used);
        let key_filter = reserve_key("NETDECK_KEY_FILTER", '/', &mut used);
        let key_sort = reserve_key("NETDECK_KEY_SORT", 's', &mut used);
        let key_quit = reserve_key("NETDECK_KEY_QUIT", 'q', &mut used);
        Self {
            page: if std::env::var("NETDECK_PAGE")
                .is_ok_and(|v| v.eq_ignore_ascii_case("bluetooth"))
            {
                Page::Bluetooth
            } else {
                Page::Wifi
            },
            networks: Vec::new(),
            selected: 0,
            details_scroll: 0,
            message: "Starting…".into(),
            input: None,
            input_title: String::new(),
            input_for: None,
            input_action: None,
            should_quit: false,
            filter: String::new(),
            sort_by_name: false,
            refresh_secs: std::env::var("NETDECK_REFRESH_SECS")
                .ok()
                .and_then(|s| s.parse().ok())
                .unwrap_or(30),
            last_refresh: Instant::now(),
            confirm: None,
            wifi_radio: false,
            bluetooth_radio: false,
            bluetooth_scanning: false,
            monochrome: std::env::var("NETDECK_MONOCHROME")
                .is_ok_and(|v| v == "1" || v.eq_ignore_ascii_case("true")),
            key_connect,
            key_disconnect,
            key_refresh,
            key_filter,
            key_sort,
            key_quit,
            history_open: false,
            history: Vec::new(),
            worker_tx,
            worker_rx,
            pending: false,
        }
    }

    pub fn refresh(&mut self, scan: bool) {
        if self.pending {
            return;
        }
        self.pending = true;
        self.message = "Refreshing in background…".into();
        let page = self.page;
        let tx = self.worker_tx.clone();
        thread::spawn(move || {
            let result = match page {
                Page::Wifi => wifi_list(scan),
                Page::Bluetooth => bluetooth_list(scan),
            };
            let wifi_radio = crate::network::wifi_radio().unwrap_or(false);
            let bluetooth_radio = crate::network::bluetooth_radio().unwrap_or(false);
            let bluetooth_scanning = bluetooth_scanning().unwrap_or(false);
            let _ = tx.send(WorkerResult {
                page,
                message: String::new(),
                networks: result,
                wifi_radio,
                bluetooth_radio,
                bluetooth_scanning,
            });
        });
    }
    pub fn action(&mut self, key: char) {
        if key == 'H' {
            self.history_open = !self.history_open;
            return;
        }
        if key == 'h' {
            if self.page != Page::Wifi {
                self.message = "Hidden networks are a Wi-Fi feature".into();
                return;
            }
            self.input = Some(String::new());
            self.input_title = "Hidden Wi-Fi network name".into();
            self.input_for = None;
            self.input_action = Some('H');
            return;
        }
        if key == 'S' && self.page == Page::Bluetooth {
            self.dispatch(vec![
                "bluetoothctl".into(),
                "scan".into(),
                if self.bluetooth_scanning {
                    "off".into()
                } else {
                    "on".into()
                },
            ]);
            return;
        }
        if matches!(key, 'W' | 'B' | 'A') {
            let turn_off = if key == 'A' {
                self.wifi_radio || self.bluetooth_radio
            } else {
                false
            };
            let mut commands = Vec::new();
            let wifi_mode = if key == 'A' {
                if turn_off { "off" } else { "on" }
            } else if self.wifi_radio {
                "off"
            } else {
                "on"
            };
            let bluetooth_mode = if key == 'A' {
                if turn_off { "off" } else { "on" }
            } else if self.bluetooth_radio {
                "off"
            } else {
                "on"
            };
            if key == 'W' || key == 'A' {
                commands.push(vec![
                    "nmcli".into(),
                    "radio".into(),
                    "wifi".into(),
                    wifi_mode.into(),
                ]);
            }
            if key == 'B' || key == 'A' {
                commands.push(vec![
                    "bluetoothctl".into(),
                    "power".into(),
                    bluetooth_mode.into(),
                ]);
            }
            self.dispatch_sequence(commands);
            return;
        }
        let Some(n) = self.selected().cloned() else {
            self.message = "No device selected".into();
            return;
        };
        if self.page == Page::Wifi && matches!(key, 'f' | 'n' | 'w' | 'a') && n.profile.is_none() {
            self.message = "This active Wi-Fi entry has no editable saved profile".into();
            return;
        }
        if self.page == Page::Wifi
            && key == 'c'
            && !n.saved
            && !n.security.is_empty()
            && n.security != "--"
        {
            self.input = Some(String::new());
            self.input_title = format!("Password for {}", n.name);
            self.input_for = Some(n.ssid);
            self.input_action = Some('c');
            return;
        }
        if key == 'f' && !n.saved {
            if self.page == Page::Wifi {
                self.message = "This Wi-Fi network is not saved".into();
            } else {
                self.message = "This device is not paired".into();
            }
            return;
        }
        if key == 'f' && n.saved {
            if let Some(args) = action_args(self.page, key, &n) {
                self.confirm = Some((format!("Forget/remove {}? [y/N]", n.name), args));
            }
            return;
        }
        if key == 'n' && self.page == Page::Wifi && n.saved {
            self.input = Some(String::new());
            self.input_title = format!("New profile name for {}", n.name);
            self.input_for = n.profile.clone();
            self.input_action = Some('n');
            return;
        }
        if key == 'w' && self.page == Page::Wifi && n.saved {
            self.input = Some(String::new());
            self.input_title = format!("New Wi-Fi password for {}", n.name);
            self.input_for = n.profile.clone();
            self.input_action = Some('w');
            return;
        }
        if key == 'a' && self.page == Page::Wifi && n.saved {
            let args = vec![
                "nmcli".into(),
                "connection".into(),
                "modify".into(),
                "id".into(),
                n.profile.clone().unwrap_or_else(|| n.name.clone()),
                "connection.autoconnect".into(),
                if n.autoconnect { "no" } else { "yes" }.into(),
            ];
            self.dispatch(args);
            return;
        }
        if key == 't' && self.page == Page::Bluetooth && n.saved {
            self.dispatch(vec![
                "bluetoothctl".into(),
                if n.trusted {
                    "untrust".into()
                } else {
                    "trust".into()
                },
                n.address,
            ]);
            return;
        }
        let Some(args) = action_args(self.page, key, &n) else {
            return;
        };
        self.dispatch(args);
    }
    pub fn dispatch(&mut self, args: Vec<String>) {
        self.dispatch_job(vec![args], None);
    }
    pub fn dispatch_sequence(&mut self, commands: Vec<Vec<String>>) {
        self.dispatch_job(commands, None);
    }
    pub fn dispatch_secret(&mut self, args: Vec<String>, secret: String) {
        self.dispatch_job(vec![args], Some(secret));
    }
    pub fn dispatch_profile_password(&mut self, profile: String, secret: String) {
        if self.pending {
            self.message = "Please wait for the current operation".into();
            return;
        }
        self.pending = true;
        self.message = "Updating Wi-Fi profile securely…".into();
        let page = self.page;
        let tx = self.worker_tx.clone();
        thread::spawn(move || {
            let output =
                update_wifi_profile_password(&profile, &secret).unwrap_or_else(|e| e.to_string());
            let networks = match page {
                Page::Wifi => wifi_list(false),
                Page::Bluetooth => bluetooth_list(false),
            };
            let wifi_radio = crate::network::wifi_radio().unwrap_or(false);
            let bluetooth_radio = crate::network::bluetooth_radio().unwrap_or(false);
            let bluetooth_scanning = bluetooth_scanning().unwrap_or(false);
            let _ = tx.send(WorkerResult {
                page,
                message: output,
                networks,
                wifi_radio,
                bluetooth_radio,
                bluetooth_scanning,
            });
        });
    }
    fn dispatch_job(&mut self, commands: Vec<Vec<String>>, secret: Option<String>) {
        if self.pending {
            self.message = "Please wait for the current operation".into();
            return;
        }
        self.pending = true;
        self.message = "Running command…".into();
        let page = self.page;
        let tx = self.worker_tx.clone();
        thread::spawn(move || {
            let mut messages = Vec::new();
            for (index, args) in commands.into_iter().enumerate() {
                let result = if index == 0 {
                    if let Some(secret) = secret.as_deref() {
                        run_with_secret(&args, secret)
                    } else {
                        run_owned(&args)
                    }
                } else {
                    run_owned(&args)
                };
                match result {
                    Ok(s) if !s.trim().is_empty() => messages.push(s.trim().to_owned()),
                    Ok(_) => {}
                    Err(e) => messages.push(e.to_string()),
                }
            }
            let output = if messages.is_empty() {
                "Action completed".into()
            } else {
                messages.join(" · ")
            };
            let networks = match page {
                Page::Wifi => wifi_list(false),
                Page::Bluetooth => bluetooth_list(false),
            };
            let wifi_radio = crate::network::wifi_radio().unwrap_or(false);
            let bluetooth_radio = crate::network::bluetooth_radio().unwrap_or(false);
            let bluetooth_scanning = bluetooth_scanning().unwrap_or(false);
            let _ = tx.send(WorkerResult {
                page,
                message: output,
                networks,
                wifi_radio,
                bluetooth_radio,
                bluetooth_scanning,
            });
        });
    }
    pub fn receive(&mut self) {
        if let Ok(result) = self.worker_rx.try_recv() {
            self.pending = false;
            self.last_refresh = Instant::now();
            self.wifi_radio = result.wifi_radio;
            self.bluetooth_radio = result.bluetooth_radio;
            self.bluetooth_scanning = result.bluetooth_scanning;
            let mut record = !result.message.is_empty();
            if result.page == self.page {
                match result.networks {
                    Ok(items) => {
                        self.networks = items;
                        if self.sort_by_name {
                            self.networks.sort_by_key(|n| n.name.to_lowercase());
                        }
                        self.selected = self.selected.min(self.networks.len().saturating_sub(1));
                        if result.message.is_empty() {
                            self.message = format!("{} devices found", self.networks.len());
                        } else {
                            self.message = result.message;
                        }
                    }
                    Err(e) => {
                        record = true;
                        self.message = if result.message.is_empty() {
                            e.to_string()
                        } else {
                            format!("{} · Refresh failed: {e}", result.message)
                        }
                    }
                }
            } else {
                // A page switch made while another page was loading should still
                // populate the newly selected page as soon as the old request ends.
                self.refresh(false);
            }
            if record {
                let seconds = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let time = format!(
                    "{:02}:{:02}:{:02} UTC",
                    (seconds / 3600) % 24,
                    (seconds / 60) % 60,
                    seconds % 60
                );
                self.history.push(format!("{time}  {}", self.message));
                if self.history.len() > 40 {
                    self.history.remove(0);
                }
            }
        }
    }

    pub fn visible_indices(&self) -> Vec<usize> {
        self.networks
            .iter()
            .enumerate()
            .filter(|(_, n)| {
                self.filter.is_empty()
                    || n.name.to_lowercase().contains(&self.filter.to_lowercase())
                    || n.address
                        .to_lowercase()
                        .contains(&self.filter.to_lowercase())
            })
            .map(|(i, _)| i)
            .collect()
    }
    pub fn selected(&self) -> Option<&Network> {
        self.visible_indices()
            .get(self.selected)
            .and_then(|i| self.networks.get(*i))
    }
    pub fn tick(&mut self) {
        if self.refresh_secs > 0
            && self.last_refresh.elapsed() >= Duration::from_secs(self.refresh_secs)
        {
            // Keep periodic refreshes from re-enabling a user-stopped Bluetooth scan.
            self.refresh(self.page == Page::Wifi);
        }
    }
    pub fn submit_input(&mut self, value: String) {
        let action = self.input_action.take();
        let target = self.input_for.take().unwrap_or_default();
        self.input = None;
        let args = match action {
            Some('s') => {
                self.set_filter(value);
                None
            }
            Some('H') => {
                if value.trim().is_empty() {
                    self.message = "Network name cannot be empty".into();
                    return;
                }
                self.input = Some(String::new());
                self.input_title = format!("Password for hidden network {value}");
                self.input_for = Some(value);
                self.input_action = Some('h');
                return;
            }
            Some('h') => {
                if target.trim().is_empty() {
                    self.message = "Network name cannot be empty".into();
                    return;
                }
                self.dispatch_secret(wifi_connect_args(&target, true), value);
                return;
            }
            Some('c') => {
                let Some(network) = self.networks.iter().find(|n| n.ssid == target && !n.saved)
                else {
                    self.message = "Selected network is no longer available".into();
                    return;
                };
                self.dispatch_secret(wifi_connect_args(&network.ssid, false), value);
                return;
            }
            Some('n') => Some(vec![
                "nmcli".into(),
                "connection".into(),
                "modify".into(),
                "id".into(),
                target,
                "connection.id".into(),
                value,
            ]),
            Some('w') => {
                self.dispatch_profile_password(target, value);
                return;
            }
            _ => None,
        };
        if let Some(args) = args {
            self.dispatch(args);
        }
    }
    pub fn set_filter(&mut self, value: String) {
        self.filter = value;
        self.selected = 0;
    }
    pub fn move_selection(&mut self, delta: isize) {
        self.details_scroll = 0;
        let len = self.visible_indices().len();
        if len > 0 {
            self.selected = (self.selected as isize + delta).clamp(0, len as isize - 1) as usize;
        } else {
            self.selected = 0;
        }
    }
    pub fn scroll_details(&mut self, delta: i16) {
        self.details_scroll = (self.details_scroll as i16 + delta).max(0) as u16;
    }
    pub fn confirm_action(&mut self, yes: bool) {
        if let Some((_, args)) = self.confirm.take() {
            if yes {
                self.dispatch(args);
            } else {
                self.message = "Action cancelled".into();
            }
        }
    }
}

fn reserve_key(name: &str, default: char, used: &mut Vec<char>) -> char {
    let requested = std::env::var(name)
        .ok()
        .and_then(|v| v.chars().next())
        .filter(|c| !c.is_control())
        .unwrap_or(default);
    let selected = if !used.contains(&requested) {
        requested
    } else {
        ['c', 'd', 'r', '/', 's', 'q', ';']
            .into_iter()
            .find(|c| !used.contains(c))
            .unwrap_or(default)
    };
    used.push(selected);
    selected
}
