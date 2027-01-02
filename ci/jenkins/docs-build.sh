#!/usr/bin/env bash
# Builds the documentation site (docs/, VitePress) into docs/.vitepress/dist, with its version and
# links into the repository pinned to the release tag (DOCS_REF, docs/.vitepress/version.ts).
# Dead links fail the build. The generated pages' data must be there first: ci/docs-data.sh
# (the Jenkinsfile runs it on the Rust agent and unstashes its files here).
#
#   ci/jenkins/docs-build.sh [<tag>]   e.g. zigbee2mqtt-rs-0.13.0; TAG_NAME by default (Jenkins)
#
# Needs node and npm.
set -euo pipefail

cd "$(dirname "$0")/../../docs"

for data in devices/devices.json devices/coverage.json devices/zha-coverage.json public/badges/devices.json \
    public/badges/zha.json reference/settings.json guide/help.txt; do
    [[ -f $data ]] || { echo "error: docs/$data is missing, run ci/docs-data.sh" >&2; exit 1; }
done

npm ci
# the ~4400 device pages need about 3 GB of heap (3.5 GB resident at the peak; 380 MB without
# them); Node's default limit is lower on a machine with 8 GB of memory (about 2 GB)
export NODE_OPTIONS="--max-old-space-size=${DOCS_HEAP_MB:-4096}${NODE_OPTIONS:+ $NODE_OPTIONS}"
DOCS_REF="${1:-${TAG_NAME:-}}" npm run build
