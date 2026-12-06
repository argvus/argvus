# Agent brand images

These assets identify the supported third-party agents; their use does not imply endorsement. Provider marks remain the property of their respective owners. No product screenshots are simulated.

- `codex.svg`: origin to be confirmed. It replaces the former `codex.png` (https://avatars.githubusercontent.com/u/14957082?v=4&s=256).
- `claude.svg`: https://raw.githubusercontent.com/simple-icons/simple-icons/develop/icons/claude.svg
- `opencode.svg`: https://raw.githubusercontent.com/anomalyco/opencode/dev/packages/console/app/src/asset/brand/opencode-logo-dark-square.svg

The OpenAI organization mark is sourced from its official GitHub organization and identifies Codex’s provider. The Claude glyph is distributed by Simple Icons (CC0); see https://github.com/simple-icons/simple-icons/blob/develop/LICENSE.md. OpenCode artwork is sourced from its official brand asset directory. Keep the marks unmodified.

Packaging note: the framed files keep the artwork and its geometry, but the mark is placed with a `<g transform>` instead of a nested `<svg>`, and editor metadata is removed. The ARGVUS Launcher loads these files through Qt’s SVG loader, which draws only the outer frame for a nested `<svg>`. `crates/argvus-ai-agents` tests this rule.

- `antigravity.svg`: https://antigravity.google/assets/image/brand/antigravity-icon__full-color.svg (official Google Antigravity press assets).
- `qwen.svg`: https://raw.githubusercontent.com/simple-icons/simple-icons/develop/icons/qwen.svg (Simple Icons; Qwen Code project: https://github.com/QwenLM/qwen-code).

- `hermes.svg`, `cursor.svg`, `kimi.svg`: https://raw.githubusercontent.com/simple-icons/simple-icons/develop/icons/{hermes,cursor,kimi}.svg (Simple Icons brand marks).

- `hermes.svg`: official Hermes Agent site artwork from https://hermes-agent.nousresearch.com/
- `kimi.svg`: official KIMI brand asset: https://moonshotai.github.io/Branding-Guide/scenarios/04-k-only/k-only-light.svg
- `qwen.svg`: Qwen logo SVG from Wikimedia Commons, sourced to QwenLM/Qwen (Apache-2.0): https://commons.wikimedia.org/wiki/File:Qwen_Logo.svg

- `hermes.svg`: official Hermes Agent mascot mark from https://github.com/NousResearch/hermes-agent/blob/main/assets/nous-girl-black.svg.
- `kimi.svg`: official KIMI color symbol only (without wordmark): https://moonshotai.github.io/Branding-Guide/scenarios/04-k-only/k-only-light.svg.

- `gemini.svg`: https://commons.wikimedia.org/wiki/File:Google_Gemini_icon_2025.svg (multicolor Google Gemini icon extracted from Google’s About Gemini page; Gemini CLI upstream: https://github.com/google-gemini/gemini-cli).

- `argvus-ferret.svg`: official ARGVUS Ferret icon, an ARGVUS project asset (not a third-party brand mark). It identifies the ARGVUS Ferret entries (`ferret`, `mind`, `prompt`) in the selector.
