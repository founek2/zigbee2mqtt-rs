#!/usr/bin/env bash
# Builds the Docker image for every architecture in ARCHES on this one machine and publishes the
# multi-arch image to every registry in IMAGES, as ci/build.sh does after one run per machine.
#
#   ./ci/build_all.sh [--no-push]
#
# The binaries are cross-compiled with cross (https://github.com/cross-rs/cross) to static musl
# executables, then each image is assembled from its binary by the Dockerfile's `prebuilt`
# stage (BINARY=prebuilt). Nothing runs emulated: the image is `scratch` plus files, and the
# assets stage runs on the build platform. Each image gets `<hash>-<arch>`, then `<hash>` and
# `latest` are (re)created from all of them, and `<version>` (Cargo.toml's, e.g. `0.9.1`) unless
# it already exists (ci/lib.sh). --no-push only builds the local images
# (`<first image>:<hash>-<arch>`).
#
# Override the targets with IMAGES="registry/a registry/b" (or IMAGE=... for a single one) and the
# architectures with ARCHES="amd64 arm64".
# Requires cross (`cargo install cross --git https://github.com/cross-rs/cross`) with docker or
# podman for its build containers, `docker login` to every registry, and the buildx plugin.
set -euo pipefail

push=1
case "${1:-}" in
    "") ;;
    --no-push) push= ;;
    *) echo "usage: $0 [--no-push]" >&2; exit 1 ;;
esac

cd "$(dirname "$0")/.."
source ci/lib.sh

if ! command -v cross >/dev/null; then
    echo "cross is missing: cargo install cross --git https://github.com/cross-rs/cross" >&2
    exit 1
fi

# The Rust target of a docker architecture.
rust_target() {
    case "$1" in
        amd64) echo x86_64-unknown-linux-musl ;;
        arm64) echo aarch64-unknown-linux-musl ;;
        *) echo "unsupported architecture '$1'" >&2; exit 1 ;;
    esac
}

# A target directory of its own, so cross's containers don't share build scripts with the
# host's builds in ./target. bin/<arch>/zigbee2mqtt-rs is the Dockerfile's `bin` build context.
target_dir=target/cross
bin_dir="${target_dir}/bin"

for arch in ${ARCHES}; do
    target="$(rust_target "${arch}")"
    echo "Compiling ${target}"
    # the release settings of the Dockerfile's `build` stage
    cross build --release --locked --target "${target}" --target-dir "${target_dir}" \
        --config profile.release.lto=true \
        --config profile.release.codegen-units=1 \
        --config profile.release.strip=true
    binary="${target_dir}/${target}/release/zigbee2mqtt-rs"
    # musl links statically; fail on any shared library dependency (scratch has none)
    if readelf -d "${binary}" | grep -q '(NEEDED)'; then
        echo "error: ${binary} is not static" >&2
        exit 1
    fi
    mkdir -p "${bin_dir}/${arch}"
    cp "${binary}" "${bin_dir}/${arch}/zigbee2mqtt-rs"
done

for arch in ${ARCHES}; do
    echo "Building $(local_tag "${arch}")"
    docker build --platform "linux/${arch}" --build-arg BINARY=prebuilt \
        --build-context "bin=${bin_dir}" -t "$(local_tag "${arch}")" .
done

if [[ -z "${push}" ]]; then
    echo "Built (not pushed): $(for arch in ${ARCHES}; do printf '%s ' "$(local_tag "${arch}")"; done)"
    exit 0
fi

for image in "${images[@]}"; do
    for arch in ${ARCHES}; do
        push_arch "${image}" "${arch}"
    done
    publish_manifest "${image}"
done
