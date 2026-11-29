#!/usr/bin/env bash
# Builds the Docker image and pushes it tagged with `latest` and the short git commit hash.
#
#   ./ci/build.sh
#
# Override the target with IMAGE=... (default below). Requires `docker login` to the registry.
set -euo pipefail

IMAGE="${IMAGE:-docker-registry-write.iotdomu.cz/founek2/zigbee2mqtt-rs}"

cd "$(dirname "$0")/.."

GIT_HASH="$(git rev-parse --short HEAD)"
if [[ -n "$(git status --porcelain)" ]]; then
    echo "warning: working tree is dirty, image ${GIT_HASH} will not match the commit" >&2
fi

echo "Building ${IMAGE}:${GIT_HASH}"
docker build \
    -t "${IMAGE}:${GIT_HASH}" \
    -t "${IMAGE}:latest" \
    .

echo "Pushing ${IMAGE}:${GIT_HASH} and ${IMAGE}:latest"
docker push "${IMAGE}:${GIT_HASH}"
docker push "${IMAGE}:latest"
