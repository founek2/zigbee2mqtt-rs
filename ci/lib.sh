# Shared by the scripts of ci/: the cross-compiled binaries' directory, and (ci/build_all.sh)
# publishing the multi-arch image as `<hash>`, `latest` and `<version>` (`<version>`: the root
# package's version in Cargo.toml, e.g. `0.9.1`, created once and never overwritten). Source it after
# `set -euo pipefail` and `cd` to the repository root. Needs cargo, jq and docker buildx.
#
# Settings (environment):
#   IMAGES  the images to publish to, space separated (IMAGE=... for a single one)
#   ARCHES  the architectures a complete image has (docker naming: amd64, arm64; armv7 and
#           armv6 are docker's linux/arm/v7 and linux/arm/v6)

IMAGES="${IMAGES:-${IMAGE:-docker-registry-write.iotdomu.cz/founek2/zigbee2mqtt-rs docker.io/founek2/zigbee2mqtt-rs}}"
ARCHES="${ARCHES:-amd64 arm64 armv7 armv6}"
read -ra images <<<"${IMAGES}"

# ci/cross-build.sh's target directory: its own, so cross's containers don't share build scripts
# with the host's builds in ./target. CROSS_TARGET_DIR moves it to a directory that outlives the
# checkout (a CI cache, e.g. a persistent volume): a release then compiles only the workspace's
# crates, not its dependencies. Cargo locks it while building, so jobs may share it.
CROSS_TARGET_DIR="${CROSS_TARGET_DIR:-target/cross}"
# What the build leaves in the checkout (never in the shared cache, which another job may be
# writing): the binaries, bin/<arch>/zigbee2mqtt-rs, and the release's archives (dist/)
BIN_DIR=target/cross/bin
DIST_DIR=target/cross/dist

# The architecture of this machine (named as in ARCHES): the one whose binaries run here.
host_arch() {
    case "$(uname -m)" in
        x86_64) echo amd64 ;;
        aarch64|arm64) echo arm64 ;;
        armv7l) echo armv7 ;;
        armv6l) echo armv6 ;;
        *) echo "unsupported machine '$(uname -m)'" >&2; exit 1 ;;
    esac
}

# The docker platform of an architecture of ARCHES.
docker_platform() {
    case "$1" in
        armv7) echo linux/arm/v7 ;;
        armv6) echo linux/arm/v6 ;;
        *) echo "linux/$1" ;;
    esac
}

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

# The local tag of ARCH's image (ci/build_all.sh --no-push).
local_tag() {
    echo "${images[0]}:${GIT_HASH}-$1"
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

# The buildx builder that publishes: docker's own builder can't push a multi-platform image
# (without the containerd image store), a docker-container one can. Created when missing.
BUILDER="${BUILDER:-zigbee2mqtt-rs}"
ensure_builder() {
    if ! docker buildx inspect "${BUILDER}" >/dev/null 2>&1; then
        echo "Creating the buildx builder ${BUILDER}"
        docker buildx create --name "${BUILDER}" --driver docker-container >/dev/null
    fi
}

# Builds the image of every architecture in ARCHES from the binaries in BIN_DIR and pushes them as
# one multi-arch image to every registry in IMAGES: `<hash>`, `latest`, and `<version>` unless it
# already exists (a released version is never replaced); only `<hash>` when HASH_ONLY is set. No
# per-architecture tag is published.
publish_images() {
    local platforms=() tags=() names=() arch image
    for arch in ${ARCHES}; do
        platforms+=("$(docker_platform "${arch}")")
    done
    for image in "${images[@]}"; do
        names+=("${image}:${GIT_HASH}")
        if [[ -n "${HASH_ONLY:-}" ]]; then
            continue
        fi
        names+=("${image}:latest")
        if tag_exists "${image}:${VERSION}"; then
            echo "${image}:${VERSION} already exists, left unchanged"
        else
            names+=("${image}:${VERSION}")
        fi
    done
    for image in "${names[@]}"; do
        tags+=(-t "${image}")
    done
    ensure_builder
    echo "Publishing ${names[*]} for ${platforms[*]}"
    # --provenance=false: no attestation manifests, which registries list as an `unknown/unknown`
    # platform
    docker buildx build --builder "${BUILDER}" --platform "$(IFS=,; echo "${platforms[*]}")" \
        --provenance=false --build-arg BINARY=prebuilt --build-context "bin=${BIN_DIR}" \
        "${tags[@]}" --push .
}
