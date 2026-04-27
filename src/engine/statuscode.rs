pub fn check_status_code(url: &str, expected_status: u16) -> Result<(), String> {
    let response = reqwest::blocking::get(url)
        .map_err(|e| format!("HTTP request failed for `{}`: {e}", url))?;

    let actual_status = response.status().as_u16();
    if actual_status != expected_status {
        return Err(format!(
            "HTTP status check failed for `{}`: got {}, expected {}",
            url, actual_status, expected_status
        ));
    }

    Ok(())
}
