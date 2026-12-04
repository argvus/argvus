# AI Agents selector

The optional `argvus-ai` package owns availability checks, the `ai` translation
catalog and agent launches. Its menu calls `argvus ai-agents --selector [ID…]`,
which opens the helper packaged with `argvus` in GTK or TUI mode.

The GTK selector uses Wayland layer-shell with the `argvus-ai-agents` namespace.
It resolves panel borders, colors and backdrop opacity from the shared
appearance configuration, and Hyprland applies the blur and fade rules.
Brand images are packaged under `/usr/share/argvus/ai-agents` and fit into
uniform logical slots while preserving their proportions.

Selecting a card closes the selector and invokes `argvus-ai launch ID`. That
command creates a separate Kitty session for the agent.

The TUI selector starts `argvus-ai launch ID` in a separate process session.
Once the launcher starts, the selector restores its terminal and exits.
The agent window has its own lifetime. Confirmed uninstalls wait for
`argvus-ai uninstall ID` to finish.
