//! Read-only estimates of the next request's locally available context.

use pi_agent::types::AgentMessage;
use pi_ai::types::{AssistantContent, Tool};

use crate::core::agent_session::AgentSession;
use crate::core::compaction::estimate_tokens;
use crate::core::messages::convert_to_llm;

/// Local estimates, deliberately independent of provider-reported billing usage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextReport {
    /// Display name of the selected model.
    pub model: String,
    /// Effective context limit, when the model publishes a positive limit.
    pub limit: Option<u64>,
    /// System instructions, active tool definitions, tool history, conversation.
    pub categories: [u64; 4],
}

impl ContextReport {
    /// Snapshot the projected branch without invoking extensions or a provider.
    pub fn from_session(session: &AgentSession) -> Self {
        let projection = session.session_manager().build_session_projection();
        let messages: Vec<AgentMessage> = convert_to_llm(&projection.messages)
            .into_iter()
            .map(AgentMessage::from)
            .collect();
        let tools = session.agent().with_state(|state| {
            state
                .tools
                .iter()
                .map(|tool| Tool::new(tool.name(), tool.description(), tool.parameters().clone()))
                .collect::<Vec<_>>()
        });
        let model = session.model();
        Self::estimate(
            model
                .as_ref()
                .map(|m| m.name.clone())
                .unwrap_or_else(|| "No model selected".into()),
            session
                .get_context_usage()
                .map(|usage| usage.context_window)
                .filter(|n| *n > 0),
            &session.system_prompt(),
            &tools,
            &messages,
        )
    }

    /// Estimate text using Pi's UTF-16-character heuristic and existing media estimator.
    /// Tool definitions are counted once, not once per historical system update.
    pub fn estimate(
        model: String,
        limit: Option<u64>,
        system: &str,
        tools: &[Tool],
        messages: &[AgentMessage],
    ) -> Self {
        let text_tokens = |text: &str| (text.encode_utf16().count() as u64).div_ceil(4);
        let mut categories = [text_tokens(system), 0, 0, 0];
        categories[1] = if tools.is_empty() {
            0
        } else {
            text_tokens(&serde_json::to_string(tools).expect("tool schemas serialize as JSON"))
        };
        for message in messages {
            match message {
                AgentMessage::System(_) => {}
                AgentMessage::ToolResult(_) => categories[2] += estimate_tokens(message),
                AgentMessage::Assistant(assistant) => {
                    // Split mixed assistant turns, rather than charging prose to tool history.
                    let mut prose = assistant.clone();
                    prose
                        .content
                        .retain(|block| !matches!(block, AssistantContent::ToolCall(_)));
                    let mut calls = assistant.clone();
                    calls
                        .content
                        .retain(|block| matches!(block, AssistantContent::ToolCall(_)));
                    categories[2] += estimate_tokens(&AgentMessage::Assistant(calls));
                    categories[3] += estimate_tokens(&AgentMessage::Assistant(prose));
                }
                _ => categories[3] += estimate_tokens(message),
            }
        }
        Self {
            model,
            limit: limit.filter(|n| *n > 0),
            categories,
        }
    }

    /// Estimated occupied context. This is not a billing total.
    pub fn total(&self) -> u64 {
        self.categories.iter().sum()
    }

    /// Category for each of 100 grid cells; four denotes free space.
    /// Over-limit estimates fill the grid without inventing a negative free area.
    pub fn grid(&self) -> [usize; 100] {
        let denominator = self.limit.unwrap_or(self.total()).max(self.total()).max(1);
        let mut grid = [4; 100];
        let mut start = 0;
        let mut cumulative = 0u64;
        for (category, tokens) in self.categories.iter().enumerate() {
            cumulative += tokens;
            let end = ((u128::from(cumulative) * 100).div_ceil(u128::from(denominator)) as usize)
                .min(100);
            grid[start..end].fill(category);
            start = end;
        }
        grid
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pi_ai::types::{UserContent, UserMessage};

    #[test]
    fn estimates_instructions_tools_and_conversation_without_billing_usage() {
        let message = AgentMessage::User(UserMessage {
            content: UserContent::Text("abcdefgh".into()),
            timestamp: 0,
            lone_surrogates_removed: false,
        });
        let report = ContextReport::estimate("test".into(), Some(100), "abcd", &[], &[message]);
        assert_eq!(report.categories, [1, 0, 0, 2]);
        assert_eq!(report.total(), 3);
        assert_eq!(report.grid().iter().filter(|n| **n == 4).count(), 97);
    }

    #[test]
    fn empty_unknown_and_overflow_limits_are_explicit() {
        let mut report = ContextReport::estimate("test".into(), Some(0), "", &[], &[]);
        assert_eq!(report.limit, None);
        assert_eq!(report.grid(), [4; 100]);
        report.limit = Some(50);
        report.categories = [25, 25, 25, 25];
        assert_eq!(report.grid().iter().filter(|n| **n == 4).count(), 0);
        for category in 0..4 {
            assert_eq!(report.grid().iter().filter(|n| **n == category).count(), 25);
        }
    }

    #[test]
    fn unicode_and_active_schemas_are_counted() {
        let report = ContextReport::estimate(
            "test".into(),
            None,
            "😀😀😀",
            &[Tool::new(
                "read",
                "Read a file",
                serde_json::json!({"type":"object"}),
            )],
            &[],
        );
        assert_eq!(report.categories[0], 2);
        assert!(report.categories[1] > 0);
        assert!(!report.grid().contains(&4));
    }
}
