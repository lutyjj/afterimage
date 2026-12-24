# Contributing

You'll need [Nix](https://nixos.org/download/) with flakes; `nix develop` has every other tool. House rules are in [AGENTS.md](AGENTS.md), the architecture in [docs/design.md](docs/design.md).

```sh
nix develop
nix run .#generate                                              # gen/ from the Smithy model and TRMNL's design system
pnpm install
AFTERIMAGE_DATA_DIR=build/data cargo run -p afterimage-server   # APIs on :8080
pnpm --filter afterimage-web dev                                 # web UI on :5173, proxied to :8080 or $AFTERIMAGE_SERVER
```

| Command | Does |
|---|---|
| `cargo nextest run` | Rust tests, including conformance with TRMNL's API |
| `pnpm --filter afterimage-web test`, `typecheck` | Web UI tests and types |
| `nix fmt` | Formats everything |
| `nix flake check` | Everything CI runs: builds, tests, lints, release image, NixOS VM test |
| `nix build .#container && ./result \| docker load` | Builds the release image |
| `nix run .#parity [CASE...]` | Compares renders with TRMNL's into `build/parity/` |
| `nix run .#trmnl-excerpt`, `nix run .#trmnl-catalog` | Refresh TRMNL's device API excerpt and model catalog |
| `nix run .#icons` | Renders the PNG icons from `web/public/icon.svg`, the one drawing of the icon |

API changes start in `model/smithy/`, then `nix run .#generate`. `gen/` is generated, so don't edit it by hand.

## Dependencies

| Change | Then |
|---|---|
| Web UI package or [linen](https://github.com/lutyjj/linen/releases) release (`pnpm --filter afterimage-web add <tarball URL>`) | Set `hash = lib.fakeHash;` in `nix/pnpm-workspace.nix`, run `nix build .#web`, paste the reported hash |
| [eyelet](https://github.com/lutyjj/eyelet/releases) release | Set its tag on both crates in `crates/server/Cargo.toml` and run `cargo update eyelet-auth eyelet-mcp`. A changed `schema.sql` needs a new migration, and a changed route or field a change in `web/src/app/auth.ts` |
| TRMNL design system release | Edit `tools/tokens/generate.py`, run `nix run .#tokens -- crates/trmnl/catalog build/tokens`, pin each printed SHA-256 in `tools/trmnl-release.json` |

To try an unreleased linen, run `pnpm link <linen checkout>` in `web/`. It touches `pnpm-workspace.yaml` and `pnpm-lock.yaml`, so don't commit those.

## Commits and releases

Commits: `type(scope): imperative subject`. Pull requests target `main`. `feat`, `fix`, `perf` and `revert` commits and breaking changes make the next release: a new TRMNL design system release is a `feat`, since it changes what screens draw, and other dependency bumps, linen's included, are `chore`.

[Release Please](https://github.com/googleapis/release-please) keeps a release pull request open from those commits since the last release: before 1.0, a `feat` bumps the patch version and a breaking change the minor one. Merging it, with a rebase, updates `Cargo.toml`, `Cargo.lock` and `CHANGELOG.md`. Once Check passes on `main` after the merge, CI tags `vX.Y.Z` on the merge and publishes `ghcr.io/lutyjj/afterimage:X.Y.Z` and `:latest` for amd64 and arm64, and the GitHub release with the changelog and the OpenAPI document. Running the Release workflow by hand with a tag publishes that tag again. A new workspace crate also goes into the `Cargo.lock` filter in `release-please-config.json`.
