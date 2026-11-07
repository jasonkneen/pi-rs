//! Offline integration coverage for the native /context command.

mod support;

use std::sync::Arc;
use std::time::Duration;

use pi_coding_agent::core::agent_session_runtime::{
    AgentSessionRuntime, CreateAgentSessionRuntimeFactory,
};
use pi_coding_agent::core::agent_session_services::AgentSessionServices;
use pi_coding_agent::core::context_report::ContextReport;
use pi_coding_agent::modes::interactive::interactive_mode::{
    InteractiveMode, InteractiveModeOptions,
};
use pi_tui::testing::VirtualTerminal;
use serde_json::json;
use support::{HarnessOptions, create_harness};

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn context_command_opens_scrolls_and_closes_without_a_provider_turn_or_session_mutation() {
    let agent_dir = tempfile::tempdir().unwrap();
    // SAFETY: this integration binary contains a single test and sets its environment before startup.
    unsafe {
        std::env::set_var("PI_CODING_AGENT_DIR", agent_dir.path());
        std::env::set_var("PI_OFFLINE", "1");
        std::env::set_var("PI_SKIP_VERSION_CHECK", "1");
    }
    let harness = create_harness(HarnessOptions {
        settings: Some(json!({"quietStartup":true})),
        ..Default::default()
    })
    .await
    .unwrap();
    let before_entries = serde_json::to_value(harness.session_manager.get_entries()).unwrap();
    let before_messages = serde_json::to_value(harness.session.messages()).unwrap();
    let report = ContextReport::from_session(&harness.session);
    assert!(
        report.categories[0] > 0,
        "current instructions must be included before the first request"
    );
    let services = AgentSessionServices {
        cwd: harness.session_manager.get_cwd(),
        agent_dir: agent_dir.path().to_string_lossy().into_owned(),
        model_runtime: harness.model_runtime.clone(),
        settings_manager: harness.settings_manager.clone(),
        resource_loader: harness.session.resource_loader(),
        diagnostics: Vec::new(),
    };
    let factory: CreateAgentSessionRuntimeFactory = Arc::new(|_| {
        Box::pin(async { Err(anyhow::anyhow!("this test does not replace sessions")) })
    });
    let runtime = Arc::new(AgentSessionRuntime::new(
        harness.session.clone(),
        &services,
        &factory,
        None,
        None,
    ));
    let terminal = VirtualTerminal::new(100, 40);
    let mode = InteractiveMode::new(
        runtime,
        Some(&InteractiveModeOptions {
            terminal: Some(Arc::new(terminal.clone())),
            ..Default::default()
        }),
    );
    mode.init().await.unwrap();
    let running = mode.clone();
    let task = tokio::spawn(async move { running.run().await });
    mode.submit("/context");
    let wait_for = |needle: &'static str| {
        let mode = mode.clone();
        let terminal = terminal.clone();
        async move {
            tokio::time::timeout(Duration::from_secs(10), async {
                loop {
                    mode.tui().request_render(false);
                    tokio::time::sleep(Duration::from_millis(30)).await;
                    let screen = terminal.get_viewport().join("\n");
                    if screen.contains(needle) {
                        break;
                    }
                }
            })
            .await
            .unwrap_or_else(|_| {
                panic!("missing {needle:?}: {}", terminal.get_viewport().join("\n"))
            });
        }
    };
    wait_for("Estimated usage by category").await;
    terminal.send_input("\x1b[6~");
    wait_for("Local estimates").await;
    terminal.send_input("\x1b");
    tokio::time::sleep(Duration::from_millis(100)).await;
    mode.tui().request_render(false);
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(
        !terminal
            .get_viewport()
            .join("\n")
            .contains("esc/left close")
    );
    assert_eq!(
        serde_json::to_value(harness.session_manager.get_entries()).unwrap(),
        before_entries
    );
    assert_eq!(
        serde_json::to_value(harness.session.messages()).unwrap(),
        before_messages
    );
    task.abort();
    mode.stop(None);
    harness.cleanup();
}
