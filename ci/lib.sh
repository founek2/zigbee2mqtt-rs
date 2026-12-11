# Shared by ci/build.sh and ci/build_all.sh: publishing per-architecture images and the
# multi-arch `<hash>`, `latest` and `<version>` manifests (`<version>`: the root package's version
# in Cargo.toml, e.g. `0.9.1`, created once and never overwritten). Source it after
# `set -euo pipefail` and `cd` to the repository root. Needs cargo, jq and docker buildx.
#
# Settings (environment):
#   IMAGES  the images to publish to, space separated (IMAGE=... for a single one)
#   ARCHES  the architectures a complete image has (docker naming: amd64, arm64)

IMAGES="${IMAGES:-${IMAGE:-docker-registry-write.iotdomu.cz/founek2/zigbee2mqtt-rs docker.io/founek2/zigbee2mqtt-rs}}"
ARCHES="${ARCHES:-amd64 arm64}"
read -ra images <<<"${IMAGES}"

GIT_HASH="$(git rev-parse --short HEAD)"
VERSION="$(cargo metadata --no-deps --format-version 1 \
    | jq -r '.packages[] | select(.name == "zigbee2mqtt-rs") | .version')"
if [[ -z "${VERSION}" ]]; then
    echo "error: no version of the zigbee2mqtt-rs package in Cargo.toml" >&2
    exit 1
fi
if [[ -n "$(git status --porcelain)" ]]; then
    echo "warning: working tree is dirty, image ${GIT_HASH} will not match the commit" >&2
fi

# The local tag a build of ARCH gets before it is published.
local_tag() {
    echo "${images[0]}:${GIT_HASH}-$1"
}

# Pushes the local build of ARCH ($2) to IMAGE ($1) as `<hash>-<arch>`.
push_arch() {
    local image="$1" arch="$2"
    local built tag
    built="$(local_tag "${arch}")"
    tag="${image}:${GIT_HASH}-${arch}"
    if [[ "${tag}" != "${built}" ]]; then
        docker tag "${built}" "${tag}"
    fi
    echo "Pushing ${tag}"
    docker push "${tag}"
}

# Whether TAG ($1) is in the registry. Fails (exits) when the registry can't tell, so a tag that
# must not be overwritten isn't taken as missing.
tag_exists() {
    local out
    if out="$(docker buildx imagetools inspect "$1" 2>&1)"; then
        return 0
    elif grep -qi "not found" <<<"${out}"; then
        return 1
    fi
    echo "error: can't tell whether $1 exists:" >&2
    echo "${out}" >&2
    exit 1
}

# (Re)creates IMAGE's ($1) `<hash>` manifest from every `<hash>-<arch>` of ARCHES in the
# registry; once all of them are there (so these are always multi-arch) also `latest`, and
# `<version>` unless it already exists (a released version is never replaced).
publish_manifest() {
    local image="$1"
    local sources=() arch tag
    for arch in ${ARCHES}; do
        tag="${image}:${GIT_HASH}-${arch}"
        if docker buildx imagetools inspect "${tag}" >/dev/null 2>&1; then
            echo "Found ${tag}"
            sources+=("${tag}")
        else
            echo "Missing ${tag}, skipping"
        fi
    done

    if [[ ${#sources[@]} -eq 0 ]]; then
        echo "error: no ${image}:${GIT_HASH}-<arch> in the registry" >&2
        exit 1
    fi

    local tags=(-t "${image}:${GIT_HASH}") all_arches
    read -ra all_arches <<<"${ARCHES}"
    if [[ ${#sources[@]} -eq ${#all_arches[@]} ]]; then
        tags+=(-t "${image}:latest")
        echo "All architectures present, publishing ${image}:${GIT_HASH} and ${image}:latest"
        if tag_exists "${image}:${VERSION}"; then
            echo "${image}:${VERSION} already exists, left unchanged"
        else
            tags+=(-t "${image}:${VERSION}")
            echo "Publishing ${image}:${VERSION}"
        fi
    else
        echo "Not all architectures present (${ARCHES}), publishing ${image}:${GIT_HASH} only, latest unchanged"
    fi

    # assembled in the registry from the per-arch manifests, nothing is pulled
    docker buildx imagetools create "${tags[@]}" "${sources[@]}"
}
