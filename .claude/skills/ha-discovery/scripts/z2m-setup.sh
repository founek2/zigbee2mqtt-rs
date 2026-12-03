#!/usr/bin/env bash
# Fetches the zigbee2mqtt npm package (the version zigbee2mqtt-rs emulates) into a cache directory
# and prints the path of its Home Assistant extension. Only the package itself is needed: the
# harness scripts stub everything the extension imports. Idempotent.
#
#   HA_JS="$(.claude/skills/ha-discovery/scripts/z2m-setup.sh)"
set -euo pipefail
VERSION="${Z2M_VERSION:-2.14.3}"
CACHE="${Z2M_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/zigbee2mqtt-rs/z2m-$VERSION}"
HA_JS="$CACHE/package/dist/extension/homeassistant.js"
if [ ! -f "$HA_JS" ]; then
    mkdir -p "$CACHE"
    (cd "$CACHE" && npm pack "zigbee2mqtt@$VERSION" --silent >/dev/null && tar xzf "zigbee2mqtt-$VERSION.tgz")
fi
echo "$HA_JS"
