use hickory_resolver::TokioAsyncResolver;
use hickory_resolver::config::{ResolverConfig, ResolverOpts};
use std::net::IpAddr;
use tokio::runtime::Builder;

use crate::config::RecordType;

fn dns_lookup(url: &str) -> Result<(RecordType, IpAddr), String> {
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("Failed to create runtime for DNS lookup: {e}"))?;

    runtime.block_on(async {
        let resolver =
            TokioAsyncResolver::tokio(ResolverConfig::default(), ResolverOpts::default());

        if let Ok(lookup) = resolver.ipv4_lookup(url).await
            && let Some(ip) = lookup.iter().next()
        {
            return Ok((RecordType::A, IpAddr::V4(ip.0)));
        }

        if let Ok(lookup) = resolver.ipv6_lookup(url).await
            && let Some(ip) = lookup.iter().next()
        {
            return Ok((RecordType::AAAA, IpAddr::V6(ip.0)));
        }

        Err(format!("No DNS entries found for `{url}`"))
    })
}

pub fn check_dns_lookup(
    url: &str,
    record_type: &RecordType,
    resolved_ip: &IpAddr,
) -> Result<(), String> {
    let (kind, ip) = dns_lookup(url)?;
    if kind != *record_type {
        return Err(format!(
            "DNS lookup for `{}` returned record type {:?}, expected {:?}",
            url, kind, record_type
        ));
    }
    if ip != *resolved_ip {
        return Err(format!(
            "DNS lookup for `{}` returned resolved ip {:?}, expected {:?}",
            url, ip, resolved_ip
        ));
    }

    Ok(())
}
