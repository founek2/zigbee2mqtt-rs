#!/usr/bin/env bash
# Installs zha-quirks and zha (pinned, from PyPI) into a virtual environment in the cache
# directory and prints the path of its Python. Idempotent. Their code runs when the registry is
# dumped (dump_registry.py), so only this environment imports it.
#
#   PY="$(.claude/skills/zha-quirks/scripts/zha-setup.sh)"
set -euo pipefail
VERSION="${ZHA_QUIRKS_VERSION:-2.6.0}"
ZHA_VERSION="${ZHA_VERSION:-2.6.0}"
CACHE="${ZHA_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/zigbee2mqtt-rs/zha-quirks-$VERSION}"
PY="$CACHE/venv/bin/python"
installed() {
    "$PY" -I -c "from importlib.metadata import version; print(version('$1'))" 2>/dev/null || true
}
if [ "$(installed zha-quirks)" != "$VERSION" ] || [ "$(installed zha)" != "$ZHA_VERSION" ]; then
    mkdir -p "$CACHE"
    uv venv -q --allow-existing "$CACHE/venv" >&2
    uv pip install -q --python "$PY" "zha-quirks==$VERSION" "zha==$ZHA_VERSION" >&2
fi
echo "$PY"
