use crate::config::MonitoringConfig;
use crate::engine::dnslookup::check_dns_lookup;
use crate::engine::httpstatuscode::check_status_code;
use crate::error::Error;

pub fn eval_rule(rule: &MonitoringConfig) -> Result<(), Error> {
    match rule {
        MonitoringConfig::DnsLookup {
            url,
            record_type,
            resolved_ip,
        } => check_dns_lookup(url, record_type, resolved_ip),
        MonitoringConfig::HttpStatusCode { url, httpstatuscode } => check_status_code(url, *httpstatuscode),
    }
}
