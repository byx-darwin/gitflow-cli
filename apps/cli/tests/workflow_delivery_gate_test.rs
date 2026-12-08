//! Verify the delivery gate and evidence displayed by the workflow status command.

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "isolated CLI fixtures use local files and explicit assertions"
)]

use std::{fs, process::Command};

use serde_json::{Value, json};

fn workflow_status(evidence: &Value) -> String {
    let temp = tempfile::tempdir().unwrap();
    let active = temp.path().join(".cache/workflows/active");
    fs::create_dir_all(&active).unwrap();
    let id = "wf-2026-12-04-001";
    let contract = json!({
        "version":"1.0", "workflow_id":id, "title":"Delivery", "mode":"standard",
        "created_at":"2026-12-04T00:00:00Z", "updated_at":"2026-12-04T00:00:00Z",
        "current_phase":3, "phases":{"3":{"name":"Execution","status":"complete","evidence":evidence}}
    });
    fs::write(active.join(format!("{id}.json")), contract.to_string()).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_rgf"))
        .args(["workflow", "status", id])
        .current_dir(temp.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn pr_evidence() -> Value {
    json!({
        "pr_url":"https://example.org/pull/1", "tests_passed":true,
        "security_check":{"status":"exempted","exemption_reason":"approved"},
        "regression_check":{"status":"passed","report_path":"test-report.md"},
        "change_surface":"production"
    })
}

#[test]
fn test_should_accept_pr_and_local_delivery_without_losing_check_details() {
    let legacy_pr = pr_evidence();
    let mut explicit_pr = legacy_pr.clone();
    explicit_pr["delivery_mode"] = json!("pr");
    let mut local = json!({
        "delivery_mode":"local_merge","merge_commit":"abcd1234","tests_passed":true,
        "security_check":{"status":"not_triggered"},"regression_check":{"status":"passed"}
    });
    local["diff_review_path"] = json!("diff.html");
    for evidence in [legacy_pr, explicit_pr, local] {
        let status = workflow_status(&evidence);
        assert!(status.contains("Phase 4: 可进入"), "{status}");
        let printed = serde_json::Deserializer::from_str(&status)
            .into_iter::<Value>()
            .next()
            .unwrap()
            .unwrap();
        assert_eq!(printed["phases"]["3"]["evidence"], evidence);
    }
}

#[test]
fn test_should_block_both_delivery_paths_on_failed_or_missing_checks() {
    for delivery_mode in ["pr", "local_merge"] {
        for check in ["security_check", "regression_check"] {
            for check_evidence in [
                json!({"status":"failed"}),
                json!({"status":"pending"}),
                json!({}),
                Value::Null,
            ] {
                let mut evidence = pr_evidence();
                evidence["delivery_mode"] = json!(delivery_mode);
                evidence["merge_commit"] = json!("abcd1234");
                if check_evidence.is_null() {
                    evidence.as_object_mut().unwrap().remove(check);
                } else {
                    evidence[check] = check_evidence;
                }
                let status = workflow_status(&evidence);
                let gate = status
                    .lines()
                    .find(|line| line.contains("Phase 4:"))
                    .unwrap();
                assert!(gate.contains("阻止") && gate.contains(check), "{gate}");
            }
        }
    }
}

#[test]
fn test_should_require_nonempty_route_evidence_and_successful_tests() {
    for (mode, field) in [("pr", "pr_url"), ("local_merge", "merge_commit")] {
        for missing in [Value::Null, json!("  ")] {
            let mut evidence = pr_evidence();
            evidence["delivery_mode"] = json!(mode);
            evidence["merge_commit"] = json!("abcd1234");
            evidence[field] = missing;
            let status = workflow_status(&evidence);
            assert!(
                status.contains(&format!("Phase 4: 阻止（缺少证据 {field}")),
                "{status}"
            );
        }
    }
    let mut evidence = pr_evidence();
    evidence["tests_passed"] = json!(false);
    assert!(workflow_status(&evidence).contains("Phase 4: 阻止（缺少证据 tests_passed"));
}
