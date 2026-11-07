# Octet feature adoption

Requested scope: all presentation, settings, execution-safety and context-inspection improvements discussed in the comparison with octet. Preserve existing Pi defaults and JSON formats. Commits are PR units; no remote publication is implied.

## PR units and acceptance

Each implementation commit must include focused tests and user documentation. Do not introduce settings without wiring them to behavior. Audit existing functionality first: pi-agent already exposes ToolReplay, for example, so crash recovery needs a gap analysis rather than a competing implementation.

1. Context inspector: `/context` opens a keyboard-scrollable, width-safe report of the active projected context, current instructions and active tool declarations. Categorize tool calls/results separately from conversation. Show a token grid, model limit, free space and explicit estimation limitations. Never invoke provider inference or extensions to inspect context. Independent.
2. Presentation configuration: optional strict presentation settings, with unchanged default rendering and unchanged Pi theme JSON. Composer styles (boxed/framed/shaded/topline), density, content width and padding. Tests for regular/fullscreen modes, resize, autocomplete and cursor positioning. Foundation for units 3–6.
3. Responsive presentation: narrow-width breakpoint, visibility of header/footer/status/reasoning/borders and per-surface padding/chrome. Preserve input and working-status visibility. Depends on 2.
4. Theme styling: semantic text attributes, structural glyphs and ASCII fallbacks, per-surface decoration, light/dark overlays and optional adaptive model accents. Validate control characters and display width; preserve extension-owned rendering. Depends on 2.
5. Layout presets and activity: Cards/Still-like presets, configurable animations/reduced motion, thinking expansion and quiet grouped activity with expansion to individual calls and failures. Depends on 2–4.
6. Prompt provenance: opt-in persisted model accent for historical prompts, compatibility-safe metadata, unchanged legacy session rendering. Depends on 4.
7. Runtime limits: turn ceiling, integer-microdollar cost ceiling/warning, command timeout and capture limits. Enforce at actual admission points, cover auxiliary model requests and unknown usage, do not promise remote cancellation or exact token prediction. Independent of presentation.
8. Tool authority: centralized effect admission, exact argument-bound one-shot approvals, workspace path restrictions, separate process/shell/edit/write/remote-read gates, source-bound extension authority. Explicitly not an OS sandbox. Audit existing hooks and Node bypasses. Independent of presentation; must precede a complete recovery guarantee.
9. Recovery: durable pre-execution receipts, completion/indeterminate settlement, torn-tail handling, no automatic replay of unresolved mutations and explicit reconciliation. Integrate existing replay/durable machinery rather than duplicating it. Depends on 8.
10. Resource/configuration controls: strict configuration, bounded automatic reload with polling/debounce/file caps, offline discovery controls, context-file controls, separate compaction model and active-context cap. Audit existing equivalents before adding keys. Independent except where shared limits apply.
11. Process integration: optional subprocess-backed tools with cancellation, bounded framing and deterministic shutdown, while retaining embedded TypeScript extensions as the default. Depends on 8 for policy integration.
12. Capability provenance: explain configured/endpoint/catalog/fallback capabilities without inferring support from model names. Independent.
13. Failure qualification: cancellation, stale owners, malformed/oversized frames, process cleanup, approval mutation/reuse, restart and interrupted writes. Each relevant PR owns its regressions; final cross-feature qualification depends on 7–12.

## Scope notes

- The early comparison is not proof of missing functionality. Existing equivalents satisfy a requested feature when verified and documented.
- Settings should be exposed in the interactive menu where meaningful, with persistence and restart tests.
- Existing Pi-compatible golden tests must remain unchanged for default settings.
- Context inspection reports local estimates, not exact provider tokenization or guaranteed post-hook request bytes.

## Progress

- Scope/dependencies recorded.
- Unit 1 implemented: native `/context`, pure category estimates, width-safe scrollable inspector, offline interactive regression and user guide. All coding-agent library tests (783), the interactive integration test (1), and targeted clippy with warnings denied passed. Full workspace qualification is not yet run.
- Unit 2 partial: `composerStyle` now offers Pi, topline, shaded, framed and boxed native editors. Once opted in through settings JSON it is configurable through `/settings`; `contentMaxWidth` optionally centers the interactive layout in regular and fullscreen modes, with resize and mouse-coordinate coverage. Density work remains. Focused component, settings, and interactive regressions (including resize, completion and cursor editing in regular and fullscreen modes) and targeted clippy passed.
- Unit 7 partial: optional per-run assistant-turn ceiling and timeout ceiling for session-owned bash tool calls and interactive shell commands. Custom operations must honor the passed timeout. Structured bash results now read only their bounded head and tail instead of loading the entire output file. Output files themselves remain unbounded. Auxiliary model requests, other execution paths and remaining limits are not covered.
- Unit 5 partial: `animateStatusIndicators: false` freezes built-in working, retry, compaction and branch-summary indicators, including extension-supplied working frames. It does not disable other animations. Pi already provides `hideThinkingBlock`, a settings-menu control, a keyboard toggle and per-run mouse overrides for thinking visibility. Presets, broader reduced motion and grouped activity remain open.
- Units 3–4, 6 and 8–13 remain unimplemented; existing equivalents require verification before declaring gaps.

## Audited existing equivalents

- Process-backed tools already exist through MCP stdio (`docs/mcp.md`, `crates/pi-mcp/src/transports/stdio.rs`): bounded JSON-RPC framing, request cancellation and process-group shutdown. This covers the process transport portion of unit 11 without replacing QuickJS; centralized authority integration from unit 8 remains open. Oversized split frames now discard the whole line rather than parsing its suffix.
- Durable tool tasks commit execution checkpoints before invoking a tool and only replay when both the checkpoint and current tool declare it safe (`crates/pi-durable/src/harness/tool/task.rs`). Unsafe interrupted tasks settle as potentially partially run. This is not yet evidence that ordinary coding-agent sessions provide the full unit 9 recovery contract.
- `--offline`/`PI_OFFLINE` already disables automatic network activity including model catalog refresh (`docs/cli.md` and `docs/environment-variables.md`). Existing `compaction.modelOverrides` tunes token thresholds, but is not a separate compaction-model selection.
