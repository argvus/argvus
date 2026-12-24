# AI Agents selector

The optional `argvus-ai` package owns availability checks, the `ai` translation
catalog and agent launches. Its menu calls `argvus ai-agents --selector [ID…]`,
which opens the helper packaged with `argvus` in GTK or TUI mode.

The GTK selector uses Wayland layer-shell with the `argvus-ai-agents` namespace.
It resolves panel borders, colors and backdrop opacity from the shared
appearance configuration, and Hyprland applies the blur and fade rules.
Brand images are packaged under `/usr/share/argvus/ai-agents` and fit into
uniform logical slots while preserving their proportions.

Brand SVGs in that directory must each contain exactly one `<svg>` element,
with no nested `<svg>` and no Inkscape or Sodipodi editor metadata. Framed
artwork that kept its mark in an inner `<svg>` with its own viewBox is now
flattened into a `<g transform>`. The ARGVUS Launcher loads these files
through the theme symlinks `argvus-ai-<id>.svg` in the hicolor icon theme,
with Qt's SVG loader, which draws only the outer frame of a nested `<svg>`.
The GTK selector uses resvg and is not affected by this rule. The regression
test `every_agent_icon_is_flat_and_renders` in
`crates/argvus-ai-agents/src/view.rs` enforces the rule and checks that each
catalog icon still renders.

Selecting a card closes the selector and invokes `argvus-ai launch ID`. That
command creates a separate Kitty session for the agent.

The TUI selector starts `argvus-ai launch ID` in a separate process session.
Once the launcher starts, the selector restores its terminal and exits.
The agent window has its own lifetime. Confirmed uninstalls wait for
`argvus-ai uninstall ID` to finish.

The TUI selector is built from `src/tui.rs` (state, input and background job)
and `src/tui/view.rs` (layout). Its frame, search field, panels and buttons come
from `argvus_tui::framed_picker`, shared with the Clipboard, SSH and Projects
pickers. The list shows alternating rows and a counter from the `selector.agents`
plural keys, with a fallback to `selector.count` for older `argvus-ai` catalogs.
Each agent has a monochrome glyph (`glyph` in `src/main.rs`), not its brand mark.
A removal is confirmed in the Details panel, where Cancel takes the place of the
main button, so a double click on that button cannot uninstall. Mouse support
covers clicks and the wheel; pasted text goes into the query.
