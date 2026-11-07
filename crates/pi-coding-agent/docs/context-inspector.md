# Inspect request context

Run `/context` in interactive mode to inspect a read-only snapshot before the next turn. The report shows:

- A 100-cell occupancy grid, with category colors and free cells marked `.`.
- The selected model and its effective context limit, when available.
- Estimated tokens for current system instructions, active tool definitions, historical tool calls/results, and conversation.
- Estimated free space and percentages of the model limit. Over-limit estimates remain visible above 100%; free space never becomes negative.

Use Up/Down to scroll, Page Up/Page Down to move a page, Home/End to jump, and Escape or Left to close. Narrow terminals stack the grid above the breakdown. Opening or closing the inspector does not send a provider request or add a session message.

These are **local estimates**, not provider-reported billing usage or exact tokenizer counts. The report uses the active branch's projected messages after context edits and compaction, the current composed system prompt, and currently active tool schemas. Historical system/tool updates are not counted repeatedly. Tool-call arguments are separated from prose even when they share an assistant turn.

Text uses Pi's existing approximate UTF-16-character/token heuristic; media uses its existing message estimator. Provider framing, codec normalization, constrained-sampling metadata and later extension hooks can change the request. Queued input and currently streaming partial output are not included. The inspector never runs extension callbacks to predict their effects. An unknown context limit is shown as unavailable, not guessed; without a limit, the grid shows the relative category mix.

Use `/session` for cumulative provider-reported usage and cost instead.
