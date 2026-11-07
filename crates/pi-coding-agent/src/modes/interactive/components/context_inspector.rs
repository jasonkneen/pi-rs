//! Scrollable, read-only request-context inspector.

use std::sync::Arc;

use parking_lot::Mutex;
use pi_tui::keys::matches_key;
use pi_tui::tui::Component;
use pi_tui::utils::{truncate_to_width, wrap_text_with_ansi};

use crate::core::context_report::ContextReport;
use crate::modes::interactive::theme::theme::{ThemeColor, theme};

/// A snapshot report shown in place of the editor. It never modifies session history.
pub struct ContextInspector {
    report: ContextReport,
    offset: Mutex<usize>,
    page_size: Mutex<usize>,
    height: Arc<dyn Fn() -> usize + Send + Sync>,
    close: Arc<dyn Fn() + Send + Sync>,
}

impl ContextInspector {
    /// Construct a report with live terminal-height bounds and a dismissal callback.
    pub fn new(
        report: ContextReport,
        height: Arc<dyn Fn() -> usize + Send + Sync>,
        close: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        Self {
            report,
            offset: Mutex::new(0),
            page_size: Mutex::new(1),
            height,
            close,
        }
    }

    fn lines(&self, width: usize) -> Vec<String> {
        let report = &self.report;
        let t = theme();
        let colors = [
            ThemeColor::Accent,
            ThemeColor::Warning,
            ThemeColor::Success,
            ThemeColor::Text,
            ThemeColor::Dim,
        ];
        let number = |n: u64| {
            if n >= 1000 {
                format!("{:.1}k", n as f64 / 1000.0)
            } else {
                n.to_string()
            }
        };
        let labels = [
            "System instructions",
            "Active tool definitions",
            "Tool calls and results",
            "Conversation",
            "Free space",
        ];
        let mut details = vec![report.model.clone()];
        if let Some(limit) = report.limit {
            details.push(format!(
                "~{}/{} tokens ({:.1}%)",
                number(report.total()),
                number(limit),
                report.total() as f64 / limit as f64 * 100.0
            ));
        } else {
            details.push(format!(
                "~{} tokens; context limit unavailable",
                number(report.total())
            ));
        }
        details.push(String::new());
        details.push("Estimated usage by category".into());
        for (i, label) in labels.iter().enumerate() {
            let tokens = if i < 4 {
                report.categories[i]
            } else {
                let Some(limit) = report.limit else { continue };
                limit.saturating_sub(report.total())
            };
            let percent = report
                .limit
                .map(|limit| format!(" ({:.1}%)", tokens as f64 / limit as f64 * 100.0))
                .unwrap_or_default();
            details.push(t.fg(
                &colors[i],
                &format!("{} {label}: ~{} tokens{percent}", i + 1, number(tokens)),
            ));
        }
        let grid: Vec<String> = report
            .grid()
            .chunks(10)
            .map(|row| {
                row.iter()
                    .map(|i| t.fg(&colors[*i], if *i == 4 { "." } else { "#" }))
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect();
        let mut lines = vec![
            t.bold("Context"),
            "Review the estimated request context before the next turn".into(),
            String::new(),
        ];
        if width >= 76 {
            for row in 0..grid.len().max(details.len()) {
                let left = grid.get(row).cloned().unwrap_or_else(|| " ".repeat(19));
                lines.push(format!(
                    "{left}    {}",
                    details.get(row).map(String::as_str).unwrap_or("")
                ));
            }
        } else {
            lines.extend(grid);
            lines.push(String::new());
            lines.extend(details);
        }
        lines.push(String::new());
        lines.push("Local estimates, not provider-reported usage. Tokenization, request framing, provider normalization and later extension hooks can change the actual request. Queued input is not included. Media uses Pi's existing estimator.".into());
        lines
            .into_iter()
            .flat_map(|line| wrap_text_with_ansi(&line, width))
            .collect()
    }
}

impl Component for ContextInspector {
    fn render(&self, width: usize) -> Vec<String> {
        if width == 0 {
            return Vec::new();
        }
        let lines = self.lines(width);
        let page_size = (self.height)().saturating_sub(1).max(1);
        *self.page_size.lock() = page_size;
        let mut offset = self.offset.lock();
        *offset = (*offset).min(lines.len().saturating_sub(page_size));
        let end = (*offset + page_size).min(lines.len());
        let mut visible = lines[*offset..end].to_vec();
        visible.push(truncate_to_width(
            &format!(
                "{}-{}/{} | up/down scroll | pgup/pgdn page | esc/left close",
                *offset + 1,
                end,
                lines.len()
            ),
            width,
            "",
            false,
        ));
        visible
    }

    fn handle_input(&self, data: &str) {
        if matches_key(data, "escape") || matches_key(data, "left") {
            (self.close)();
            return;
        }
        let page = *self.page_size.lock();
        let mut offset = self.offset.lock();
        if matches_key(data, "up") {
            *offset = offset.saturating_sub(1)
        }
        if matches_key(data, "down") {
            *offset = offset.saturating_add(1)
        }
        if matches_key(data, "pageUp") {
            *offset = offset.saturating_sub(page)
        }
        if matches_key(data, "pageDown") {
            *offset = offset.saturating_add(page)
        }
        if matches_key(data, "home") {
            *offset = 0
        }
        if matches_key(data, "end") {
            *offset = usize::MAX
        }
    }

    fn handles_input(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pi_tui::utils::visible_width;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn report_is_width_bounded_scrollable_and_dismissible() {
        let closed = Arc::new(AtomicBool::new(false));
        let flag = closed.clone();
        let component = ContextInspector::new(
            ContextReport {
                model: "test".into(),
                limit: Some(100),
                categories: [1, 2, 3, 4],
            },
            Arc::new(|| 8),
            Arc::new(move || {
                flag.store(true, Ordering::SeqCst);
            }),
        );
        for width in [0, 1, 10, 40, 80, 120] {
            let lines = component.render(width);
            assert!(
                lines.iter().all(|line| visible_width(line) <= width),
                "width {width}: {lines:?}"
            );
            assert!(lines.len() <= 8);
        }
        let first = component.render(80);
        component.handle_input("\x1b[6~");
        assert_ne!(first, component.render(80));
        component.handle_input("\x1b[F");
        component.render(20);
        component.handle_input("\x1b[H");
        assert_eq!(first, component.render(80));
        component.handle_input("\x1b");
        assert!(closed.load(Ordering::SeqCst));
    }
}
