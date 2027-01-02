# Contributing to zigbee2mqtt-rs

zigbee2mqtt-rs reimplements [zigbee2mqtt](https://www.zigbee2mqtt.io) in Rust. Its behaviour
(MQTT topics and payloads, error messages, `database.db` and `configuration.yaml`) must match
zigbee2mqtt, zigbee-herdsman and zigbee-herdsman-converters, so most changes start by reading the
TypeScript they port. The versions followed are listed in
[Compatibility](https://founek2.github.io/zigbee2mqtt-rs/reference/compatibility).

Bug reports and pull requests are welcome. For a bigger change, open an issue first, so we can
agree on the design before you write it.

## Setup

```bash
scripts/fetch-assets.sh          # zigbee2mqtt's web UI and settings schema (GPL-3.0, not in the repository)
cargo build
cargo install cargo-nextest      # the test runner
```

## Where to start

* **Support a device:** every supported device is a Rhai script in
  `crates/devices/definitions/<brand>/`. [Support new
  devices](https://founek2.github.io/zigbee2mqtt-rs/device-support/support-new-devices) shows how
  to write and test one, and the [device script
  API](https://founek2.github.io/zigbee2mqtt-rs/device-support/script-api) lists what scripts can
  do. A port of a zigbee-herdsman-converters definition follows the `migrate-converter` skill in
  `.claude/skills/migrate-converter/`, which also has the tools that compare a script with
  zigbee2mqtt's definition. A device zigbee2mqtt doesn't have is welcome too. Every entry in
  `docs/verified.yaml` has an `origin`: `zigbee2mqtt` for a port, `zha` or words that say where
  the definition comes from otherwise.
* **Everything else:** [Code layout](https://founek2.github.io/zigbee2mqtt-rs/development/code-layout)
  describes the crates, and [CLAUDE.md](CLAUDE.md) the rules the code follows: which layer holds
  what, the one place each mechanism lives in, types over JSON, locks and the single-threaded
  runtime. Read it before your first change in Rust.

## Before you open a pull request

```bash
cargo fmt --check
cargo clippy --workspace --all-targets    # 0 warnings
cargo nextest run --workspace
cargo test --workspace --doc
cargo run -q -- validate crates/devices/definitions   # when you changed device scripts
```

A changed behaviour comes with a test that pins zigbee2mqtt's behaviour, with values taken from
its source or tests.

## Commit messages

The GitHub release of a version lists the commits since the previous one, grouped by the type
of their subject (`ci/release-notes.sh`), so subjects follow
[Conventional Commits](https://www.conventionalcommits.org):

```
type(scope): what changed
```

* `type`:
  * `feat`: new behaviour, devices or settings ("Features");
  * `fix`: a bug ("Fixes");
  * `perf`: speed or memory ("Performance");
  * `docs`: documentation only ("Documentation");
  * `refactor`, `test`, `ci`, `chore` (version bumps, tooling): "Other changes".
* `scope` (optional): the crate or area, e.g. `devices`, `adapter`, `zigbee`, `app`, `api`.
* A change that breaks users (a setting, a topic or payload, the database, the public API of a
  crate others use) gets a `!` after the scope (`feat(devices)!: ..`) or a
  `BREAKING CHANGE: ..` line in the body. Breaking changes are listed first.
* The subject is the line of the release notes: say what a user gets, not how
  (`feat(devices): Moes ZM6LT1 and ZM7LT3`, not `feat: batch`). Details go into the body.

## Releases

Maintainers release with `ci/release.sh`: it publishes the changed crates to crates.io and tags
them. The main package's tag (`zigbee2mqtt-rs-{version}`) starts the release pipeline
(`Jenkinsfile`): the binaries for amd64, arm64, armv7 and armv6, the GitHub release with them, the
Docker image and the documentation site.

## License

By contributing, you agree that your contributions are licensed under the [MIT License](LICENSE).
