//! Size-limited JSON input shared by prechecks and failure analysis.

#![allow(
    clippy::disallowed_types,
    reason = "Bounded local reads run inside spawn_blocking"
)]

use std::io::Read;

use serde::de::DeserializeOwned;

pub(in crate::commands) async fn read_bounded_json<T: DeserializeOwned>(
    path: String,
    limit: u64,
) -> miette::Result<T> {
    let bytes = tokio::task::spawn_blocking(move || read_bounded_file(&path, limit))
        .await
        .map_err(|_| miette::miette!("Issue precheck file read failed"))??;
    serde_json::from_slice(&bytes).map_err(|_| miette::miette!("Issue precheck JSON is invalid"))
}

fn read_bounded_file(path: &str, limit: u64) -> miette::Result<Vec<u8>> {
    let safe = gitflow_core::SafePath::new_allow_absolute(path)
        .map_err(|_| miette::miette!("Issue precheck file path is invalid"))?;
    let file = std::fs::File::open(safe.as_path())
        .map_err(|_| miette::miette!("Issue precheck file cannot be opened"))?;
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| miette::miette!("Issue precheck file cannot be read"))?;
    if u64::try_from(bytes.len()).unwrap_or(u64::MAX) > limit {
        return Err(miette::miette!("Issue precheck file is too large"));
    }
    Ok(bytes)
}
