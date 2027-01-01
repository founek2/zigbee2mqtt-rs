#!/usr/bin/env bash
# Builds the Docker image for every architecture in ARCHES on this one machine and publishes it as
# one multi-arch image to every registry in IMAGES.
#
#   ./ci/build_all.sh [--no-push | --hash-only]
#
# The binaries are cross-compiled by ci/cross-build.sh to static musl executables
# (target/cross/bin/<arch>/zigbee2mqtt-rs), then each image is assembled from its binary by the
# Dockerfile's `prebuilt` stage (BINARY=prebuilt). Nothing runs emulated: the image is `scratch`
# plus files, and the assets stage runs on the build platform. The multi-arch image is pushed as
# `<hash>`, `latest` and `<version>` (Cargo.toml's, e.g. `0.9.1`) unless that already exists
# (ci/lib.sh); no per-architecture tag is published. --hash-only pushes only `<hash>`, leaving
# `latest` and `<version>` as they are (an image to try before releasing it). --no-push only builds
# local images, one per architecture (`<first image>:<hash>-<arch>`).
#
# Override the targets with IMAGES="registry/a registry/b" (or IMAGE=... for a single one) and the
# architectures with ARCHES="amd64 arm64 armv7 armv6". BUILDER names the buildx builder that
# publishes (a docker-container one, created when missing; default zigbee2mqtt-rs).
# Requires what ci/cross-build.sh does, `docker login` to every registry, and the buildx plugin.
set -euo pipefail

push=1
hash_only=
case "${1:-}" in
    "") ;;
    --no-push) push= ;;
    --hash-only) hash_only=1 ;;
    *) echo "usage: $0 [--no-push | --hash-only]" >&2; exit 1 ;;
esac
if [[ $# -gt 1 ]]; then
    echo "usage: $0 [--no-push | --hash-only]" >&2
    exit 1
fi

cd "$(dirname "$0")/.."
source ci/lib.sh

./ci/cross-build.sh

if [[ -z "${push}" ]]; then
    for arch in ${ARCHES}; do
        echo "Building $(local_tag "${arch}")"
        docker build --platform "$(docker_platform "${arch}")" --build-arg BINARY=prebuilt \
            --build-context "bin=${BIN_DIR}" -t "$(local_tag "${arch}")" .
    done
    echo "Built (not pushed): $(for arch in ${ARCHES}; do printf '%s ' "$(local_tag "${arch}")"; done)"
    exit 0
fi

HASH_ONLY="${hash_only}" publish_images
