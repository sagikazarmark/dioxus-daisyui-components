set lazy
set default-list
set ignore-comments

# The demo app: `just demo <recipe>`.
mod demo

# The URL a Component dependency on this Registry names.
registry_url := "https://github.com/sagikazarmark/dioxus-daisyui-components.git"

# Run the CI checks.
ci: ci-lib demo::ci

# Check the Registry and installation fixtures.
ci-lib: check-workflows fmt clippy test doc audit deny install

# Check formatting.
fmt:
    cargo fmt --all --check

# Lint the Registry with its default features.
clippy:
    cargo clippy --all-targets --locked -- --deny warnings

# Run the Rust test suite: documentation policy, primitive pins, and the field convention.
test:
    cargo test --locked

# Build the documentation, denying rustdoc warnings.
[env("RUSTDOCFLAGS", "--deny warnings")]
doc:
    cargo doc --no-deps --locked

# Audit Cargo.lock for vulnerable crates.
audit:
    cargo audit

# Check advisories, bans, licenses and sources.
deny:
    cargo deny --locked check

# Seam 1: `dx components add` into fresh copies of tests/fixtures/install, compiled for the host and
# for wasm. See docs/adr/0007-acceptance-testing-is-fully-automated.md.
[doc("Install the Registry into a scratch app and compile it.")]
install: install-closure install-registry

# Install each dependency-bearing Component (one with Component dependencies, or with `time`, whose
# manifest enables the JS clock) alone and compile the closure it pulls in.
[doc("Install each dependency-bearing Component alone and compile its closure.")]
install-closure:
    #!/usr/bin/env bash
    set -euo pipefail

    for manifest in src/components/*/component.json; do
        jq --exit-status \
            '((.componentDependencies // []) | length > 0) or any(.cargoDependencies[]?; .name == "time")' \
            "$manifest" >/dev/null || continue

        component="$(basename "$(dirname "$manifest")")"
        echo "==> $component"
        just _install "closure-$component" add --path "$PWD" "$component"
    done

# List and install the entire Registry, then compile it for the host and for wasm.
install-registry:
    dx components list --path "$PWD"
    just _install registry add --all --force --path "$PWD"

# Runs `dx components <args>` in a fresh copy of the fixture under target/install/<name>, then
# compiles it. The copies share compiled dependencies, but never installed source.
[private]
[positional-arguments]
_install name *args:
    #!/usr/bin/env bash
    set -euo pipefail

    shift
    root="$PWD"
    app="$root/target/install/{{ name }}"

    rm -rf "$app"
    mkdir -p "$(dirname "$app")"
    cp -R tests/fixtures/install "$app"
    cd "$app"

    export CARGO_TARGET_DIR="$root/target/install-target"
    export CARGO_PROFILE_DEV_DEBUG=0
    export CARGO_INCREMENTAL=0

    dx components "$@"

    # dx runs cargo add in varying order. Resolve the finished scratch manifest
    # once so ahash doesn't lock getrandom 0.3 alongside its wasm dependency on 0.4.
    cargo generate-lockfile
    cargo check --locked
    cargo check --locked --target wasm32-unknown-unknown

# `dx components add` fetches a Component dependency on this Registry from GitHub at the revision
# its manifest pins, so a change to a Component reaches the Components that depend on it only once
# they name a pushed commit that carries it. Every other pin, the primitive's included, is left
# alone. The revision defaults to the checked-out commit.
[doc("Pin every Component dependency on the Registry to one revision.")]
pin-component-dependencies rev="":
    #!/usr/bin/env bash
    set -euo pipefail

    rev="{{ rev }}"
    rev="${rev:-$(git rev-parse HEAD)}"

    for manifest in src/components/*/component.json; do
        # A reference the pin does not reach is one this would silently leave behind: a
        # dependency written without a rev, or with it before its git.
        URL="{{ registry_url }}" REV="$rev" perl -0 -i -pe '
            my $references = () = /"git":\s*"\Q$ENV{URL}\E"/g;
            my $pins = s/("git":\s*"\Q$ENV{URL}\E",\s*"rev":\s*)"[^"]*"/$1"$ENV{REV}"/g;
            die "$ARGV: a component dependency on the Registry has no rev to replace\n"
                if $references != $pins;
        ' "$manifest"
    done

    git status --short -- src/components

# The whole of Seam 2, screenshot comparisons included: builds the demo at the base commit and
# at the change, and drives both in the pinned Playwright container, so Docker has to be running.
# Takes `--base <ref>`, `--reuse`, and arguments for `playwright test`; see the script.
[doc("Run the whole browser seam, rendering included, in the pinned container.")]
[positional-arguments]
check-browser *args:
    ./scripts/check-browser.sh "$@"

# Validate GitHub Actions workflows.
check-workflows:
    actionlint .github/workflows/*.yaml

# Test with a temporary devenv process manager, or reuse the running stack.
e2e-lightpanda:
    #!/usr/bin/env bash
    set -euo pipefail
    if ! devenv processes list >/dev/null 2>&1; then
        devenv up -d demo:serve lightpanda
        trap 'devenv down' EXIT
    fi
    devenv processes wait --timeout 600
    devenv shell -- just smoke-browser

# Run inside the development shell with the app and Lightpanda running.
smoke-browser:
    test -f tests/browser/node_modules/@playwright/test/package.json || npm ci --prefix tests/browser --ignore-scripts --no-audit --no-fund
    node tests/browser/lightpanda.mjs
