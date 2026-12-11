use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::net::IpAddr;
use std::path::Path;

#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub monitors: HashMap<String, MonitorSpec>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MonitorSpec {
    #[serde(flatten)]
    pub rule: MonitoringConfig,
    pub run_interval: u64,
    #[serde(default = "default_signal_after_subsequent_fails")]
    pub signal_after_subsequent_fails: u32,
    pub failure_webhook: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "type")]
pub enum MonitoringConfig {
    #[serde(rename = "dnslookup")]
    DnsLookup {
        url: String,
        record_type: RecordType,
        resolved_ip: IpAddr,
    },
    #[serde(rename = "httpstatuscode")]
    HttpStatusCode { url: String, httpstatuscode: u16 },
}

#[allow(clippy::upper_case_acronyms)]
#[derive(Debug, Deserialize, Serialize, PartialEq, Eq, Clone, Copy)]
pub enum RecordType {
    A,
    AAAA,
    CNAME,
    MX,
    TXT,
}

const fn default_signal_after_subsequent_fails() -> u32 {
    1
}

impl Config {
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        if !path.exists() {
            return Err(format!("no config file found: {}", path.display()));
        }

        let yaml = fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_yaml::from_str::<Self>(&yaml).map_err(|e| {
            format!(
                "Failed to parse config file: {} with error: {}",
                path.display(),
                e
            )
        })
    }

    pub fn query() -> Result<Self, String> {
        Self::load_from_file("oma.yaml")
    }
}
