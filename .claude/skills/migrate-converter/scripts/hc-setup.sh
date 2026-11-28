#!/usr/bin/env bash
# Installs zigbee-herdsman-converters (the version zigbee2mqtt-rs emulates) into a cache directory
# and prints the NODE_PATH to use with hc-definition.js. Idempotent.
#
#   export NODE_PATH="$(.claude/skills/migrate-converter/scripts/hc-setup.sh)"
set -euo pipefail
VERSION="${HC_VERSION:-26.125.0}"
CACHE="${HC_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/zigbee2mqtt-rs/hc-$VERSION}"
if [ ! -f "$CACHE/node_modules/zigbee-herdsman-converters/package.json" ]; then
    mkdir -p "$CACHE"
    npm install --prefix "$CACHE" --no-audit --no-fund --silent "zigbee-herdsman-converters@$VERSION" >&2
fi
echo "$CACHE/node_modules"
