ARG RUST_VERSION=1.96

# --- build: static binary --------------------------------------------------------------------
FROM rust:${RUST_VERSION}-alpine AS build
RUN apk add --no-cache musl-dev binutils
WORKDIR /src

# the musl target links statically by default (verified below); smaller / faster release
# binary without touching Cargo.toml
ENV CARGO_PROFILE_RELEASE_LTO=true \
    CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1 \
    CARGO_PROFILE_RELEASE_STRIP=true

# dependencies first (cached as long as Cargo.toml / Cargo.lock do not change)
COPY Cargo.toml Cargo.lock ./
# patched dependencies ([patch.crates-io] in Cargo.toml)
COPY vendor vendor
RUN mkdir src && echo 'fn main() {}' > src/main.rs \
    && cargo build --release --locked \
    && rm -rf src target/release/deps/zigbee2mqtt_rs* target/release/zigbee2mqtt-rs

# device definitions (devices/<brand>/<device>.rhai) are bundled into the binary by build.rs
COPY build.rs ./
COPY devices devices
COPY src src
# fail unless fully static (static-pie, no shared library dependencies)
RUN cargo build --release --locked \
    && ! readelf -d target/release/zigbee2mqtt-rs | grep -q '(NEEDED)' \
    && cp target/release/zigbee2mqtt-rs /zigbee2mqtt-rs

# --- web UI + settings schema (GPL-3.0 zigbee2mqtt artifacts, fetched at build time) ---------
FROM alpine:3 AS assets
RUN apk add --no-cache bash curl tar tzdata
WORKDIR /src
COPY scripts scripts
ARG Z2M_VERSION=2.14.3
ARG WINDFRONT_VERSION=2.15.1
RUN Z2M_VERSION=${Z2M_VERSION} WINDFRONT_VERSION=${WINDFRONT_VERSION} ./scripts/fetch-assets.sh

# --- runtime ---------------------------------------------------------------------------------
FROM scratch
# time zones for TZ=... (Tuya time sync, last_seen: ISO_8601_local)
COPY --from=assets /usr/share/zoneinfo /usr/share/zoneinfo
WORKDIR /app
COPY --from=build /zigbee2mqtt-rs /app/zigbee2mqtt-rs
COPY --from=assets /src/assets /app/assets

# configuration.yaml, database.db, state.json, coordinator_backup.json; own definitions in
# /app/data/external (optional, ignored when missing)
VOLUME /app/data
EXPOSE 8080
ENV TZ=UTC
ENTRYPOINT ["/app/zigbee2mqtt-rs"]

CMD ["--data", "/app/data", "--external-devices", "/app/data/external"]
