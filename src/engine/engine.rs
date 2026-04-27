use crate::config::RuleSpec;
use crate::engine::dnslookup::check_dns_lookup;
use crate::engine::statuscode::check_status_code;

pub fn eval_rule(rule: &RuleSpec) -> Result<(), String> {
    match rule {
        RuleSpec::DnsLookup {
            url,
            record_type,
            resolved_ip,
        } => check_dns_lookup(url, record_type, resolved_ip),
        RuleSpec::StatusCode { url, statuscode } => check_status_code(url, *statuscode),
    }
}
