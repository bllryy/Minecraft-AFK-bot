use anyhow::Result;

/// Small wrapper around `azalea_auth::auth` to authenticate a cache_key (usually an email).
///
/// This uses `azalea_auth::auth` which will open a device-code flow in the terminal if no cache
/// is available. For details see Azalea Auth docs: https://docs.rs/azalea-auth and
/// README: https://github.com/azalea-rs/azalea/tree/main/azalea-auth
pub async fn login(cache_key: &str) -> Result<azalea_auth::AuthResult, azalea_auth::AuthError> {
    // For now we don't write a cache file; azalea-auth will prompt the user.
    let opts = azalea_auth::AuthOpts {
        cache_file: None,
        ..Default::default()
    };

    let res = azalea_auth::auth(cache_key, opts).await?;
    Ok(res)
}
