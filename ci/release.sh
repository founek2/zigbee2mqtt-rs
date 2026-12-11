#!/usr/bin/env bash
# Publishes to crates.io every workspace package whose version isn't there yet, in dependency
# order, tags each published one `{crate}-{version}` (an annotated tag on HEAD, pushed to origin),
# then deletes what the release built.
#
# crates.io limits how many crates one account publishes in a row (new crates especially) and
# answers "429 Too Many Requests" beyond it. --max N publishes only the first N pending packages
# in dependency order; run the script again later for the rest.
#
# The packaging and the verification builds run in a target directory of their own, removed at
# the end (also when publishing fails), so they don't pile up in ./target with every release.
#
# Usage: ci/release.sh [--max N] [cargo publish options]   e.g. --dry-run, --allow-dirty
# Needs: cargo (logged in with `cargo login`), curl, jq.
set -euo pipefail

cd "$(dirname "$0")/.."

max=
publish_args=()
while [ $# -gt 0 ]; do
    case $1 in
        --max) max=${2:?--max needs a number}; shift 2 ;;
        --max=*) max=${1#--max=}; shift ;;
        *) publish_args+=("$1"); shift ;;
    esac
done
if [ -n "$max" ] && ! [[ $max =~ ^[1-9][0-9]*$ ]]; then
    echo "--max needs a positive number, got '$max'" >&2
    exit 1
fi

# The crates.io sparse index path of a crate name.
index_path() {
    local name=${1,,}
    case ${#name} in
        1) echo "1/$name" ;;
        2) echo "2/$name" ;;
        3) echo "3/${name:0:1}/$name" ;;
        *) echo "${name:0:2}/${name:2:2}/$name" ;;
    esac
}

# Whether crates.io has version $2 of crate $1.
is_published() {
    local status body found
    body=$(mktemp)
    status=$(curl -sS -o "$body" -w '%{http_code}' "https://index.crates.io/$(index_path "$1")")
    case $status in
        200) jq -r '.vers' "$body" | grep -qxF "$2" && found=0 || found=1 ;;
        404) found=1 ;;
        *) echo "crates.io index returned HTTP $status for $1" >&2; rm -f "$body"; exit 1 ;;
    esac
    rm -f "$body"
    return $found
}

metadata=$(cargo metadata --no-deps --format-version 1)
target_dir=$(jq -r '.target_directory' <<<"$metadata")

# Pending packages and the workspace packages each one needs published first. Dev-dependencies
# don't order publishing (cargo ignores them too; they may form cycles). `publish = false`
# packages are `"publish": []` and never published.
declare -A deps_of=()
declare -A version_of=()
pending=()
while read -r name version deps; do
    if is_published "$name" "$version"; then
        echo "already published: $name $version"
    else
        echo "to publish:        $name $version"
        pending+=("$name")
        deps_of[$name]=$deps
        version_of[$name]=$version
    fi
done < <(jq -r '.packages[] | select(.publish != []) | [.name, .version,
    ([.dependencies[] | select(.path != null and .kind != "dev") | .name] | unique | join(","))]
    | join(" ")' <<<"$metadata")

if [ ${#pending[@]} -eq 0 ]; then
    echo "Nothing to publish."
    exit 0
fi

# Dependency order: repeatedly take the packages whose pending dependencies are all taken.
declare -A taken=()
order=()
while [ ${#order[@]} -lt ${#pending[@]} ]; do
    progress=
    for name in "${pending[@]}"; do
        [ -n "${taken[$name]:-}" ] && continue
        ready=1
        IFS=, read -ra deps <<<"${deps_of[$name]}"
        for dep in "${deps[@]}"; do
            if [ -n "${deps_of[$dep]+x}" ] && [ -z "${taken[$dep]:-}" ]; then ready=; break; fi
        done
        if [ -n "$ready" ]; then
            taken[$name]=1
            order+=("$name")
            progress=1
        fi
    done
    if [ -z "$progress" ]; then
        echo "dependency cycle among the pending packages" >&2
        exit 1
    fi
done

if [ -n "$max" ] && [ "$max" -lt ${#order[@]} ]; then
    echo "Publishing $max of ${#order[@]} (--max); run again later for: ${order[*]:$max}"
    order=("${order[@]:0:$max}")
fi
echo "Publishing: ${order[*]}"

release_dir="$target_dir/release-publish"
trap 'echo "Removing $release_dir"; rm -rf "$release_dir"' EXIT

dry_run=
for arg in "${publish_args[@]}"; do
    case $arg in -n|--dry-run) dry_run=1 ;; esac
done

# Tags `{crate}-{version}` for each package of this run that crates.io now has; also after a
# failed `cargo publish`, which may have published the first packages before failing. Pushes
# the tags it created to origin.
tag_published() {
    local name tag created=()
    for name in "${order[@]}"; do
        tag="$name-${version_of[$name]}"
        if git rev-parse -q --verify "refs/tags/$tag" >/dev/null; then
            echo "tag exists:        $tag"
        elif is_published "$name" "${version_of[$name]}"; then
            git tag -a "$tag" -m "$name ${version_of[$name]}"
            created+=("$tag")
            echo "tagged:            $tag"
        else
            echo "not published, not tagged: $tag"
        fi
    done
    if [ ${#created[@]} -gt 0 ]; then
        echo "Pushing tags: ${created[*]}"
        if ! git push origin "${created[@]}"; then
            echo "pushing the tags failed; push them with: git push origin ${created[*]}" >&2
            return 1
        fi
    fi
}

packages=()
for name in "${order[@]}"; do packages+=(-p "$name"); done
status=0
CARGO_TARGET_DIR="$release_dir" cargo publish "${packages[@]}" "${publish_args[@]}" || status=$?
if [ -z "$dry_run" ]; then
    tag_published || { [ "$status" -ne 0 ] || status=1; }
fi
exit $status
