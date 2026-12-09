#!/usr/bin/env bash
# Fetches the zigbee2mqtt npm package (the version zigbee2mqtt-rs emulates) and the dependencies its
# bridge extension loads (settings: ajv, js-yaml; zigbee-herdsman and zigbee-herdsman-converters at
# the versions zigbee2mqtt pins) into a cache directory. Prints two lines: the package directory
# and the NODE_PATH for its dependencies. No install scripts run (no native builds). Idempotent.
#
#   { read -r Z2M; read -r NODE_PATH; } < <(.claude/skills/bridge-snapshots/scripts/z2m-setup.sh)
#   export NODE_PATH
set -euo pipefail
VERSION="${Z2M_VERSION:-2.14.3}"
CACHE="${Z2M_CACHE:-${XDG_CACHE_HOME:-$HOME/.cache}/zigbee2mqtt-rs/z2m-$VERSION}"
PACKAGE="$CACHE/package"
DEPS="$CACHE/bridge-deps"
if [ ! -f "$PACKAGE/package.json" ]; then
    mkdir -p "$CACHE"
    (cd "$CACHE" && npm pack "zigbee2mqtt@$VERSION" --silent >/dev/null && tar xzf "zigbee2mqtt-$VERSION.tgz")
fi
if [ ! -d "$DEPS/node_modules/zigbee-herdsman-converters" ]; then
    mkdir -p "$DEPS"
    # zigbee2mqtt's own version ranges for what the bridge extension, its models and utils import
    node -e '
        const deps = require(process.argv[1]).dependencies;
        const wanted = ["ajv", "bind-decorator", "fast-deep-equal", "fflate", "humanize-duration",
            "js-yaml", "winston-transport", "zigbee-herdsman", "zigbee-herdsman-converters"];
        const out = {name: "z2m-bridge-deps", private: true, dependencies: {}};
        for (const d of wanted) out.dependencies[d] = deps[d];
        require("fs").writeFileSync(process.argv[2], JSON.stringify(out, null, 2));
    ' "$PACKAGE/package.json" "$DEPS/package.json"
    (cd "$DEPS" && npm install --ignore-scripts --omit=optional --no-audit --no-fund --silent >&2)
fi
echo "$PACKAGE"
echo "$DEPS/node_modules"
