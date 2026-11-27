#!/usr/bin/env bash
# Downloads the original zigbee2mqtt web UI (windfront) and the zigbee2mqtt settings JSON
# schema into ./assets. Both are GPL-3.0 licensed zigbee2mqtt artifacts and are therefore
# fetched at setup time instead of being vendored into this repository.
#
#   assets/frontend/              -> set `frontend.package_dir: assets/frontend` in configuration.yaml
#   assets/settings.schema.json   -> published as `config_schema` in bridge/info (Settings page)
set -euo pipefail

Z2M_VERSION="${Z2M_VERSION:-2.14.3}"
WINDFRONT_VERSION="${WINDFRONT_VERSION:-2.15.1}"
REGISTRY="https://registry.npmjs.org"

cd "$(dirname "$0")/.."
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

echo "Fetching zigbee2mqtt-windfront ${WINDFRONT_VERSION}"
curl -fsSL "${REGISTRY}/zigbee2mqtt-windfront/-/zigbee2mqtt-windfront-${WINDFRONT_VERSION}.tgz" | tar xz -C "$tmp"
rm -rf assets/frontend
mkdir -p assets
cp -r "$tmp/package/dist" assets/frontend

echo "Fetching zigbee2mqtt ${Z2M_VERSION} settings schema"
curl -fsSL "${REGISTRY}/zigbee2mqtt/-/zigbee2mqtt-${Z2M_VERSION}.tgz" | tar xz -C "$tmp" package/dist/util/settings.schema.json
cp "$tmp/package/dist/util/settings.schema.json" assets/settings.schema.json

echo "Done: assets/frontend, assets/settings.schema.json"
