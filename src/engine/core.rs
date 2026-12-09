use crate::config::MonitoringConfig;
use crate::engine::dnslookup::check_dns_lookup;
use crate::engine::statuscode::check_status_code;

pub fn eval_rule(rule: &MonitoringConfig) -> Result<(), String> {
    match rule {
        MonitoringConfig::DnsLookup {
            url,
            record_type,
            resolved_ip,
        } => check_dns_lookup(url, record_type, resolved_ip),
        MonitoringConfig::HttpStatusCode { url, statuscode } => check_status_code(url, *statuscode),
    }
}
