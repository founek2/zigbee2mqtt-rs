#!/usr/bin/env bash
# Builds the Docker image for the host architecture and publishes a multi-arch image to every
# registry in IMAGES (the iotdomu.cz registry and Docker Hub by default).
#
#   ./ci/build.sh
#
# Each run pushes `<hash>-<arch>` (e.g. `abc1234-amd64`), then looks up which of the
# architectures in ARCHES already have a `<hash>-<arch>` tag in the registry and (re)creates the
# `<hash>` tag from all of them. `latest` is updated only when all ARCHES are present, and so is
# `<version>` (Cargo.toml's), which is created once and never overwritten. Run it on
# x86 first, then on arm64 (same commit): the second run merges both into one multi-arch image
# and moves `latest` to it. Each image in IMAGES is handled on its own. ci/build_all.sh builds
# both architectures on one machine instead.
#
# Override the targets with IMAGES="registry/a registry/b" (or IMAGE=... for a single one) and the
# architectures with ARCHES="amd64 arm64".
# Requires `docker login` to every registry and the buildx plugin (for `imagetools`).
set -euo pipefail

cd "$(dirname "$0")/.."
source ci/lib.sh

# docker's own architecture naming (amd64, arm64, ...), not uname's (x86_64, aarch64)
ARCH="$(docker version --format '{{.Server.Arch}}')"

echo "Building $(local_tag "${ARCH}")"
docker build -t "$(local_tag "${ARCH}")" .

for image in "${images[@]}"; do
    push_arch "${image}" "${ARCH}"
    publish_manifest "${image}"
done
