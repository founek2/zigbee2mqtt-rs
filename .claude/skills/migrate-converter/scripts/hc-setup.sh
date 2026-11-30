#!/usr/bin/env bash
# Installs zigbee-herdsman-converters and zigbee-herdsman (the versions zigbee2mqtt 2.14.3 pins, which
# zigbee2mqtt-rs emulates) into a cache directory and prints the NODE_PATH to use with
# hc-definition.js. Idempotent.
#
#   export NODE_PATH="$(.claude/skills/migrate-converter/scripts/hc-setup.sh)"
set -euo pipefail
VERSION="${HC_VERSION:-26.125.0}"
HERDSMAN_VERSION="${HERDSMAN_VERSION:-11.2.0}"
CACHE="${HC_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/zigbee2mqtt-rs/hc-$VERSION}"
installed() {
    node -p "require('$CACHE/node_modules/$1/package.json').version" 2>/dev/null || true
}
if [ "$(installed zigbee-herdsman-converters)" != "$VERSION" ] ||
    [ "$(installed zigbee-herdsman)" != "$HERDSMAN_VERSION" ]; then
    mkdir -p "$CACHE"
    npm install --prefix "$CACHE" --no-audit --no-fund --silent \
        "zigbee-herdsman-converters@$VERSION" "zigbee-herdsman@$HERDSMAN_VERSION" >&2
fi
echo "$CACHE/node_modules"
