use crate::err;
use crate::error::Error;

pub fn check_status_code(url: &str, expected_status: u16) -> Result<(), Error> {
    let response = reqwest::blocking::get(url)
        .map_err(|e| err!(with: e, "HTTP request failed for `{}`", url))?;

    let actual_status = response.status().as_u16();
    if actual_status != expected_status {
        return Err(Error::new(
            format!(
                "HTTP status check failed for `{}`: got {}, expected {}",
                url, actual_status, expected_status
            ),
            None,
        ));
    }

    Ok(())
}
