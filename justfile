# Arguments reach a recipe as `$1`, `$2`, ... unsplit and unglobbed: `-p 'bedrock_network*'`
# arrives as the two words cargo expects.
set positional-arguments

# List the recipes.
default:
    @just --list

# Run every check CI runs, over the whole workspace.
ready: fmt-check clippy test check-versions check-generated doctest

# Format every crate.
fmt:
    cargo fmt --all

# Fail on any file `fmt` would change.
fmt-check:
    cargo fmt --all --check

# Lint every target under every feature; any warning fails.
clippy:
    cargo clippy --workspace --all-targets --all-features -- -D warnings

# Run the tests under nextest's CI profile: the workspace, or the packages given (`-p bedrock_level`).
test *packages='--workspace':
    cargo nextest run --profile ci "$@"

# Build each version crate the way the facade does, without its `version` feature.
check-versions:
    cargo check -p bedrock_network_protocol --no-default-features

# Run the doctests, which nextest skips.
doctest *packages='--workspace':
    cargo test --doc "$@"

# Run every generator and fail if one changed a file: a generated file is what its generator
# writes. `script-meta` and `actor-types` read the game's metadata, so they run only when
# `BEDROCK_ADDON_CORPUS` names it.
check-generated:
    #!/usr/bin/env bash
    set -euo pipefail
    # Each file that differs from HEAD, with a hash of what it holds now.
    state() {
        { git diff HEAD --name-only; git ls-files --others --exclude-standard; } | sort -u |
            while read -r file; do
                if [ -f "$file" ]; then sha256sum "$file"; else echo "deleted  $file"; fi
            done
    }
    before="$(state)"
    cargo xtask
    cargo xtask addon-features
    cargo xtask entity-schemas
    cargo xtask generate-palette
    if [ -n "${BEDROCK_ADDON_CORPUS:-}" ]; then
        cargo xtask script-meta --samples "$BEDROCK_ADDON_CORPUS/bedrock-samples"
        cargo xtask actor-types --samples "$BEDROCK_ADDON_CORPUS/bedrock-samples"
    else
        echo "SKIPPED (not a pass): script-meta and actor-types: BEDROCK_ADDON_CORPUS is not set"
    fi
    changed="$(diff <(echo "$before") <(state) | sed -n 's/^[<>] [^ ]*  //p' | sort -u || true)"
    if [ -n "$changed" ]; then
        echo "a generator rewrote these files; commit what it wrote:" >&2
        echo "$changed" >&2
        exit 1
    fi
