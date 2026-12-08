//! Bounded read-only Issue quality precheck input and optional Jev call.

use gitflow_core::{
    decision::DecisionResponse,
    issue_quality::{IssueQualityInput, IssueQualityReport, precheck, report_from_response},
};

use crate::commands::shared::json::read_bounded_json;

const MAX_INPUT_BYTES: u64 = 12_000;
const MAX_RESPONSE_BYTES: u64 = 131_072;

/// Run deterministic input validation and optional typed semantic advice.
///
/// # Errors
///
/// Returns a content-free error for invalid input or unreadable files.
pub async fn handle(
    input: String,
    response: Option<String>,
    live: bool,
) -> miette::Result<IssueQualityReport> {
    let input: IssueQualityInput = read_bounded_json(input, MAX_INPUT_BYTES).await?;
    let request = input
        .decision_request()
        .map_err(|e| miette::miette!("{e}"))?;
    if let Some(path) = response {
        let saved: DecisionResponse = read_bounded_json(path, MAX_RESPONSE_BYTES).await?;
        return Ok(report_from_response(&request, &saved));
    }
    if live {
        return live_report(&input).await;
    }
    precheck(&input, None)
        .await
        .map_err(|e| miette::miette!("{e}"))
}

#[cfg(feature = "gitflow-jev")]
async fn live_report(input: &IssueQualityInput) -> miette::Result<IssueQualityReport> {
    if std::env::var("GF_DECISION_PROVIDER").as_deref() != Ok("jev") {
        return precheck(input, None)
            .await
            .map_err(|e| miette::miette!("{e}"));
    }
    let Ok(engine) = gitflow_jev::JevEngine::from_env() else {
        return precheck(input, None)
            .await
            .map_err(|e| miette::miette!("{e}"));
    };
    precheck(input, Some(&engine))
        .await
        .map_err(|e| miette::miette!("{e}"))
}

#[cfg(not(feature = "gitflow-jev"))]
async fn live_report(input: &IssueQualityInput) -> miette::Result<IssueQualityReport> {
    precheck(input, None)
        .await
        .map_err(|e| miette::miette!("{e}"))
}
