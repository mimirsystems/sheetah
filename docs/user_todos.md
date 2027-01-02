# User todos

Manual follow-ups that need human action (not automated in this branch).

## Review / merge (required)

- Review and merge the open Wave 0 PR queue in order (do **not** merge out of order): #351, #358, #360, #369, #370, #371, #372. CI `cargo-audit` on older branches may be unblocked by #372.
- Review `feat/recent-items` (this worktree branch) after its base lands; decide stack/base and ask the agent to open a PR. Do not merge without explicit approval in the current conversation.

## Desktop (XDG/MIME)

- On the target Linux machine, run `./scripts/install-desktop.sh` to install/refresh the desktop entry.
- Verify file-manager / `xdg-open` opens or imports `.csv`, `.tsv`, and `.md` files with Sheetah (`sheetah-gpui %F`).
- If TUI file associations are wanted, decide whether to add a TUI file-arg open/import path or a dedicated desktop entry.

## Parallax / Android

- Build and install a fresh Parallax APK on device/emulator and manually verify:
  - recent-note/table/view palette entries open the expected item;
  - command palette pin toggle and pinned-item persistence;
  - global search / normal palette behavior (regression smoke).
- If the build is on the dev machine, use `./scripts/serve-apk.sh --release-arm64` and send the printed URL (per `AGENTS.md`), then stop the server after install.

## Product / persistence decisions

- Confirm source of truth for command-palette history/favorites (pinned/recent): workspace config vs global settings. Current state is mixed (GPUI workspace/global settings path, Parallax local file + settings fallback, model `TogglePalettePin` updates global settings).
- Confirm whether recent items should be workspace-scoped in UI (per-workspace settings) in addition to global recording.

## Optional polish

- Add switcher UI surfacing for recent notes/tables/views (palette surfacing exists).
- Add TUI file-arg open/import handling for associations.
- Regenerate screenshots/goldens/docs if a user-visible UI change is made for these items.
