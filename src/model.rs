#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Wifi,
    Bluetooth,
    Vpn,
}

#[derive(Clone)]
pub struct Network {
    pub name: String,
    pub ssid: String,
    pub adapter: String,
    pub address: String,
    pub signal: String,
    pub security: String,
    pub channel: String,
    pub rate: String,
    pub frequency: String,
    pub ipv4: String,
    pub gateway: String,
    pub dns: String,
    pub rssi: Option<i16>,
    pub battery: Option<String>,
    pub trusted: bool,
    pub autoconnect: bool,
    pub active: bool,
    pub saved: bool,
    pub profile: Option<String>,
}
