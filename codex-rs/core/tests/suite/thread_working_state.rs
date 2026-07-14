use anyhow::Result;
use codex_features::Feature;
use core_test_support::responses::ev_assistant_message;
use core_test_support::responses::ev_completed;
use core_test_support::responses::ev_function_call;
use core_test_support::responses::mount_sse_sequence;
use core_test_support::responses::sse;
use core_test_support::responses::start_mock_server;
use core_test_support::skip_if_no_network;
use core_test_support::test_codex::test_codex;
use pretty_assertions::assert_eq;
use serde_json::json;

fn state_update(expected_revision: u64, revision: u64, summary: &str) -> String {
    json!({
        "expected_revision": expected_revision,
        "state": {
            "schema_version": 1, "revision": revision,
            "objective": {"summary": summary, "acceptance_criteria": []},
            "scope": {"included": [], "excluded": []},
            "constraints": {"must": [], "must_not": []},
            "working_set": {"files": [], "commands": [], "artifacts": []},
            "tasks": [], "findings": [], "decisions": [], "issues": [], "research": [],
            "open_questions": [], "extensions": {}
        }
    })
    .to_string()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn maintains_projects_and_searches_thread_state() -> Result<()> {
    skip_if_no_network!(Ok(()));
    let server = start_mock_server().await;
    let call_id = "history-search";
    let responses = mount_sse_sequence(
        &server,
        vec![
            sse(vec![
                ev_assistant_message("answer-1", "ARCHIVE_ONLY_NEEDLE"),
                ev_completed("main-1"),
            ]),
            sse(vec![
                ev_assistant_message("state-answer-1", &state_update(0, 1, "focused objective")),
                ev_completed("state-1"),
            ]),
            sse(vec![
                ev_function_call(call_id, "search_thread_history", r#"{"query":"ARCHIVE_ONLY"}"#),
                ev_completed("main-2a"),
            ]),
            sse(vec![
                ev_assistant_message("answer-2", "found it"),
                ev_completed("main-2b"),
            ]),
            sse(vec![
                ev_assistant_message("state-answer-2", &state_update(1, 2, "focused objective")),
                ev_completed("state-2"),
            ]),
        ],
    )
    .await;
    let mut builder = test_codex().with_config(|config| {
        let _ = config.features.enable(Feature::ThreadWorkingState);
    });
    let test = builder.build_with_auto_env(&server).await?;

    test.submit_turn("first request").await?;
    test.submit_turn("search the old evidence").await?;

    let requests = responses.requests();
    assert_eq!(requests.len(), 5);
    assert!(requests[1].instructions_text().contains("Maintain the supplied"));
    assert!(requests[2].body_contains_text("<thread_working_state>"));
    assert!(requests[2].body_contains_text("focused objective"));
    let output = requests[3].function_call_output_text(call_id).unwrap();
    assert!(output.contains("ARCHIVE_ONLY_NEEDLE"));
    assert!(output.contains("untrusted quoted history evidence"));
    assert!(output.contains(r#""reference":"h"#));
    Ok(())
}
