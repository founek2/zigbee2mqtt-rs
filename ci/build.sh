#!/usr/bin/env bash
# Builds the Docker image for the host architecture and publishes a multi-arch image.
#
#   ./ci/build.sh
#
# Each run pushes `<hash>-<arch>` (e.g. `abc1234-amd64`), then looks up which of the
# architectures in ARCHES already have a `<hash>-<arch>` tag in the registry and (re)creates the
# `<hash>` tag from all of them. `latest` is updated only when all ARCHES are present. Run it on
# x86 first, then on arm64 (same commit): the second run merges both into one multi-arch image
# and moves `latest` to it.
#
# Override the target with IMAGE=... and the architectures with ARCHES="amd64 arm64".
# Requires `docker login` to the registry and the buildx plugin (for `imagetools`).
set -euo pipefail

IMAGE="${IMAGE:-docker-registry-write.iotdomu.cz/founek2/zigbee2mqtt-rs}"
ARCHES="${ARCHES:-amd64 arm64}"

cd "$(dirname "$0")/.."

GIT_HASH="$(git rev-parse --short HEAD)"
if [[ -n "$(git status --porcelain)" ]]; then
    echo "warning: working tree is dirty, image ${GIT_HASH} will not match the commit" >&2
fi

# docker's own architecture naming (amd64, arm64, ...), not uname's (x86_64, aarch64)
ARCH="$(docker version --format '{{.Server.Arch}}')"
ARCH_TAG="${IMAGE}:${GIT_HASH}-${ARCH}"

echo "Building ${ARCH_TAG}"
docker build -t "${ARCH_TAG}" .

echo "Pushing ${ARCH_TAG}"
docker push "${ARCH_TAG}"

# collect every architecture of this commit that is already in the registry
sources=()
for arch in ${ARCHES}; do
    tag="${IMAGE}:${GIT_HASH}-${arch}"
    if docker buildx imagetools inspect "${tag}" >/dev/null 2>&1; then
        echo "Found ${tag}"
        sources+=("${tag}")
    else
        echo "Missing ${tag}, skipping"
    fi
done

if [[ ${#sources[@]} -eq 0 ]]; then
    echo "error: ${ARCH_TAG} was pushed but cannot be found in the registry" >&2
    exit 1
fi

# `latest` only moves once every architecture is available, so it is always multi-arch
tags=(-t "${IMAGE}:${GIT_HASH}")
read -ra all_arches <<<"${ARCHES}"
if [[ ${#sources[@]} -eq ${#all_arches[@]} ]]; then
    tags+=(-t "${IMAGE}:latest")
    echo "All architectures present, publishing ${IMAGE}:${GIT_HASH} and ${IMAGE}:latest"
else
    echo "Not all architectures present (${ARCHES}), publishing ${IMAGE}:${GIT_HASH} only, latest unchanged"
fi

# assembled in the registry from the per-arch manifests, nothing is pulled
docker buildx imagetools create "${tags[@]}" "${sources[@]}"
