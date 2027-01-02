# Future work (TODO)

## Panels: rearrange, resize, toggle

Add panel/layout support so users can rearrange, resize, and toggle panels on/off to view multiple files and UI systems at once.

- Allow split/multi-pane layouts (notes + table + tree/search/details side by side).
- Support drag/reorder, resize handles, and show/hide toggles per panel.
- Persist layout per workspace (and sensible defaults globally).
- Ensure keyboard/command access for every panel action (command-driven).
- Define model-level layout state (panel ids, sizes, visibility, focus) so all frontends render the same concept.

## Platform-agnostic UI in `sheetah-model`

Move all platform-agnostic UI logic into `sheetah-model` and make frontends primarily renderers + native event adapters.

- Move remaining UI state machines/view-model logic (menus, prompts, layout, list selection, panel focus, quick switch/switcher presentation state) into model.
- Keep frontends responsible only for native input translation, rendering, and platform capabilities.
- Expose deterministic render/view models and command/event handlers from model.
- Reduce duplicated UI behavior across TUI/GPUI/Parallax by sharing the same model-driven UI logic.
- Add tests in `sheetah-model` for UI state transitions and command handling.
