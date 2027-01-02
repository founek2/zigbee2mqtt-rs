#!/usr/bin/env bash
# Generates what the documentation site (docs/) renders from the sources, with cargo, and node or
# docker for herdsman-converters' definitions, so it can run where Rust is installed and the site
# be built elsewhere:
#
#   devices    docs/devices/devices.json: the device pages, from the bundled definitions
#              (`zigbee2mqtt-rs print-definition --site`); docs/devices/coverage.json: how many of
#              zigbee-herdsman-converters' definitions are ported (`print-definition --coverage`),
#              counted against docs/devices/herdsman.json, herdsman's models (`coverage.js
#              --snapshot` of the migrate-converter skill, with node and npm, else in the
#              NODE_IMAGE docker image, node:26-trixie-slim by default); and the README's badge,
#              docs/public/badges/devices.json (a shields.io endpoint, published with the site);
#              docs/devices/zha-coverage.json and the badge docs/public/badges/zha.json: how many
#              of the devices of ZHA's quirks a definition matches (`print-definition
#              --zha-coverage`), counted against docs/devices/zha.json (`dump_registry.py
#              --snapshot` of the zha-quirks skill, with uv, else in the UV_IMAGE docker image,
#              ghcr.io/astral-sh/uv:python3.13-trixie-slim by default)
#   reference  docs/reference/settings.json: the settings reference, from the settings' doc
#              comments (`print-definition --settings`); docs/guide/help.txt: the command line of
#              the getting started page (`--help`)
#
#   ci/docs-data.sh [--prebuilt] [devices|reference]...   all of them by default
#
# With --prebuilt it runs the release binary ci/cross-build.sh left for this machine's
# architecture (target/cross/bin/<arch>/zigbee2mqtt-rs) instead of compiling a debug build.
#
# docs/package.json's `npm run devices` / `npm run reference` call it; the Jenkinsfile runs it on
# the Rust agent after the release build (--prebuilt) and hands the files to the site's build
# (ci/jenkins/docs-build.sh).
set -euo pipefail

cd "$(dirname "$0")/.."

# zigbee2mqtt-rs: `cargo run` by default, the cross-compiled one with --prebuilt.
run() {
    cargo run --locked --bin zigbee2mqtt-rs -- "$@"
}
if [[ ${1:-} == --prebuilt ]]; then
    shift
    source ci/lib.sh
    binary="${BIN_DIR}/$(host_arch)/zigbee2mqtt-rs"
    [[ -x $binary ]] || { echo "error: $binary is missing, run ci/cross-build.sh" >&2; exit 1; }
    run() {
        "$binary" "$@"
    }
fi

# herdsman-converters' models by vendor file (`coverage.js --snapshot`) on stdout. The scripts go
# into the container on stdin rather than as a mount, which also works where docker is the
# host's and this runs in a container of its own (Jenkins' agent).
herdsman_snapshot() {
    local scripts=.claude/skills/migrate-converter/scripts
    local snapshot='export NODE_PATH="$(./hc-setup.sh)" && node js/coverage.js --snapshot'
    if command -v node >/dev/null && command -v npm >/dev/null; then
        (cd "$scripts" && bash -c "$snapshot")
    else
        tar -C "$scripts" -c hc-setup.sh js |
            docker run --rm -i "${NODE_IMAGE:-node:26-trixie-slim}" \
                bash -c "mkdir /work && cd /work && tar -x && $snapshot"
    fi
}

# The devices of ZHA's quirks by quirk file (`dump_registry.py --snapshot`) on stdout, from
# zha-quirks installed from PyPI (zha-setup.sh); in a container like herdsman_snapshot without uv.
zha_snapshot() {
    local scripts=.claude/skills/zha-quirks/scripts
    local snapshot='"$(./zha-setup.sh)" -I dump_registry.py --snapshot'
    if command -v uv >/dev/null; then
        (cd "$scripts" && bash -c "$snapshot")
    else
        tar -C "$scripts" -c zha-setup.sh dump_registry.py |
            docker run --rm -i "${UV_IMAGE:-ghcr.io/astral-sh/uv:python3.13-trixie-slim}" \
                bash -c "mkdir /work && cd /work && tar -x && $snapshot"
    fi
}

parts=("$@")
if [[ ${#parts[@]} -eq 0 ]]; then
    parts=(devices reference)
fi
for part in "${parts[@]}"; do
    case $part in
        devices)
            run print-definition --site docs/devices/devices.json
            herdsman_snapshot > docs/devices/herdsman.json.tmp
            mv docs/devices/herdsman.json.tmp docs/devices/herdsman.json
            run print-definition --coverage docs/devices/coverage.json \
                --badge docs/public/badges/devices.json
            zha_snapshot > docs/devices/zha.json.tmp
            mv docs/devices/zha.json.tmp docs/devices/zha.json
            run print-definition --zha-coverage docs/devices/zha-coverage.json \
                --badge docs/public/badges/zha.json ;;
        reference)
            run print-definition --settings docs/reference/settings.json
            run --help > docs/guide/help.txt ;;
        *) echo "usage: $0 [devices|reference]..." >&2; exit 1 ;;
    esac
done
