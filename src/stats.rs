use crate::request;
// this is a key=value list that is not in json form
request::request!(Cfg, "/getcfg.cgi", nyquest::Request::get);

#[derive(serde::Deserialize, Debug)]
pub struct TestMode {
    pub countdown_started: u32,
    pub time_left: u32,
    pub active: u32,
}
request::request!(Test, "/test_mode.cgi", nyquest::Request::get, TestMode);

#[derive(serde::Deserialize, Debug)]
pub struct Chain {
    pub number: u32,
    pub name: String,
}

#[derive(serde::Deserialize, Debug)]
pub struct ChainName {
    pub name: String,
}

#[derive(serde::Deserialize, Debug)]
pub struct Interface {
    pub enabled: bool,
    pub hwaddr: String,
    pub ifname: String,
    pub mtu: u32,
    pub status: InterfaceStatus,
    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct Ip6Addr {
    pub addr: String,
    pub plen: u16,
}

#[derive(serde::Deserialize, Debug)]
pub struct InterfaceStatus {
    pub duplex: bool,
    pub ipaddr: String,
    pub plugged: bool,
    pub rx_bytes: u64,
    pub rx_errors: u32,
    pub speed: i32,
    pub tx_bytes: u64,
    pub tx_errors: u32,
    pub ip6addr: Option<Vec<Ip6Addr>>,
    pub snr: Option<Vec<u32>>,
    pub cable_len: Option<u32>,

    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct HostStatus {
    pub host: Host,
    pub firewall: Firewall,
    pub services: Services,
    pub genuine: String,
    pub portfw: bool,
    pub chain_names: Vec<ChainName>,
    pub interfaces: Vec<Interface>,
    pub ntpclient: NtpClient,
    pub provmode: ProvMode,
    pub unms: Unms,
    pub wireless: Wireless,

    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct Host {
    pub hostname: String,
    pub uptime: u64,
    pub time: String,
    pub timestamp: u64,
    pub fwversion: String,
    pub devmodel: String,
    pub netrole: String,
    pub loadavg: f32,
    pub totalram: u64,
    pub freeram: u64,
    pub temperature: f32,
    pub cpuload: f32,
    pub height: Option<serde_json::Value>,
    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct Services {
    pub dhcpd: bool,
    pub pppoe: bool,
    pub dhcpc: bool,
    pub airview: u32,
    pub dhcp6d_stateful: bool,
    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct Firewall {
    pub eb6tables: bool,
    pub ebtables: bool,
    pub ip6tables: bool,
    pub iptables: bool,
    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct Wireless {
    pub chanbw: u32,
    pub compat_11n: u8,
    pub tx_chainmask: u8,
    pub throughput: Throughput,
    pub sta: Vec<serde_json::Value>,
    pub band: u32,
    pub essid: String,
    pub rx_idx: u32,
    pub tx_idx: u32,
    pub security: String,
    pub count: u32,
    pub apmac: String,
    pub frequency: u32,
    pub rx_nss: u32,
    pub rstatus: u32,
    pub mode: String,
    pub cac_state: u32,
    pub cac_timeout: u32,
    pub antenna_gain: u32,
    pub dfs: u32,
    pub distance: u32,
    pub noisef: u32,
    pub txpower: u32,
    pub aprepeater: bool,
    pub hide_essid: u32,
    pub center1_freq: u32,
    pub rx_chainmask: u8,
    pub tx_nss: u32,
    pub ieeemode: String,
    pub polling: Polling,
    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct Polling {
    pub tx_use: u32,
    pub r#use: u32,
    pub rx_use: u32,
    pub gps_sync: bool,
    pub fixed_frame: bool,
    pub dcap: u32,
    pub ucap: u32,
    pub ff_cap_rep: bool,
    pub flex_mode: u32,
    pub atpc_status: u32,

    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct Throughput {
    pub tx: u32,
    pub rx: u32,
}

#[derive(serde::Deserialize, Debug)]
pub struct NtpClient {
    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct ProvMode {
    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct Unms {
    pub status: u32,
    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

request::request!(Status, "/status.cgi", nyquest::Request::get, HostStatus);

#[derive(serde::Deserialize, Debug)]
pub struct HostWarnings {
    #[serde(rename = "isDefaultPasswd")]
    pub default_password: bool,
    #[serde(rename = "customScripts")]
    pub custom_scripts: bool,
    #[serde(rename = "isWatchdogReset")]
    pub watchdog_reset: u8,
    pub label: u8,
    #[serde(rename = "emergReasonCode")]
    pub emergency_reason_code: i8,
    pub firmware: FirmwareWarnings,
}

#[derive(serde::Deserialize, Debug)]
pub struct FirmwareWarnings {
    pub uploaded: bool,
    pub version: String,
    #[serde(rename = "isThirdParty")]
    pub third_party: bool,
}

request::request!(
    Warnings,
    "/api/warnings",
    nyquest::Request::get,
    HostWarnings
);

/// NOTE: this will return None if the management server is running.
#[derive(serde::Deserialize, Debug)]
pub struct Airview {
    #[serde(rename = "stFreqGridNumPts")]
    pub st_frequency_grid_points: u32,
    #[serde(rename = "stFreqGridLabels")]
    pub st_frequency_grid_labels: Vec<u32>,

    #[serde(rename = "mtFreqGridNumPts")]
    pub mt_frequency_grid_points: u32,
    #[serde(rename = "mtFreqGridLabels")]
    pub mt_frequency_grid_labels: Vec<u32>,
    #[serde(rename = "mtUpdateInterval")]
    pub mt_update_interval: u32,
    #[serde(rename = "mtTimeNum")]
    pub mt_time_num: u32,

    #[serde(rename = "ltFreqGridNumPts")]
    pub lt_frequency_grid_points: u32,
    #[serde(rename = "ltFreqGridLabels")]
    pub lt_frequency_grid_labels: Vec<u32>,
    #[serde(rename = "ltUpdateInterval")]
    pub lt_update_interval: u32,
    #[serde(rename = "ltTimeNum")]
    pub lt_time_num: u32,

    #[serde(rename = "latestPower")]
    pub latest_power: Vec<u32>,
    #[serde(rename = "instantPowerNumFrames")]
    pub insant_power_frame_count: u32,
    #[serde(rename = "stPowrNum")]
    pub st_power_num: i32,
    #[serde(rename = "stPowrDel")]
    pub st_power_del: i32,
    #[serde(rename = "stPowrMin")]
    pub st_power_min: i32,
    #[serde(rename = "pwrHistogram")]
    pub power_histogram: Vec<Vec<i32>>,
    #[serde(rename = "instantPower")]
    pub instant_power: Vec<Vec<i32>>,

    #[serde(rename = "totalSamples")]
    pub total_samples: Vec<i32>,

    #[serde(rename = "latestAnze")]
    pub latest_anze: Vec<Vec<i32>>,
    #[serde(rename = "mediumAnze")]
    pub medium_anze: Vec<Vec<i32>>,

    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

request::request!(
    AirviewData,
    "/airviewdata.cgi",
    nyquest::Request::get,
    Airview
);

#[derive(serde::Deserialize, Debug)]
pub struct Am {
    pub chan_info: ChannelInfo,
    pub sta_spect_data: Vec<serde_json::Value>,
    pub local_spect_data: LocalSpectData,
    pub freq_info: FrequencyInfo,

    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct ChannelInfo {
    pub center_freq: Vec<u32>,
    pub bw: Vec<u32>,
    pub max_pow: Vec<u32>,
    pub number: u32,
    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct LocalSpectData {
    pub age: u64,
    pub anze_per_mhz: Vec<u32>,
    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

#[derive(serde::Deserialize, Debug)]
pub struct FrequencyInfo {
    pub number: u32,
    pub center_freq: Vec<u32>,
    #[serde(flatten)]
    pub rest: std::collections::HashMap<String, serde_json::Value>,
}

request::request!(AmData, "/amdata.cgi", nyquest::Request::get, Am);

//request!(Discovery, "/discovery.cgi", nyquest::Request::get);
// request!(Survey, "/survey.json.cgi")
// FIXME theres a lot others (which arent necessary right now, & require parameters)
