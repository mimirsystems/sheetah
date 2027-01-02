#!/usr/bin/env bash
set -euo pipefail

# Install Sheetah desktop entry and refresh desktop/mime caches (user-local).
# Run from the workspace root: ./scripts/install-desktop.sh

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
appdir="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
mkdir -p "$appdir"
install -m 0644 "$root/packaging/linux/sheetah-gpui.desktop" "$appdir/sheetah-gpui.desktop"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$appdir" || true
fi
if command -v update-mime-database >/dev/null 2>&1 && [ -d "${XDG_DATA_HOME:-$HOME/.local/share}/mime" ]; then
  update-mime-database "${XDG_DATA_HOME:-$HOME/.local/share}/mime" || true
fi

echo "Installed $appdir/sheetah-gpui.desktop"
echo "CSV/TSV/Markdown files can now be associated with Sheetah (xdg-open / file manager)."
