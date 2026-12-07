set ignore-comments := true

# The URL a Component dependency on this Registry names.
registry_url := "https://github.com/sagikazarmark/dioxus-daisyui-components.git"

# List the recipes.
[private]
default:
    @just --list --unsorted

# Run the CI jobs (the Preview's included; deploying it is not).
ci: fmt clippy test doc install preview-build test-browser

# Check formatting.
fmt:
    cargo fmt --all --check

# Not `--all-features`: `desktop` links the system WebView, which `web` does not need to lint the
# same Preview source.
[doc("Run clippy over the library and the browser Preview.")]
clippy:
    cargo clippy --all-targets --features web --locked -- --deny warnings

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
    cargo check
    cargo check --target wasm32-unknown-unknown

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

# Build the Preview's stylesheet (Tailwind CSS and daisyUI) into assets/style.css.
preview-css:
    npm ci
    npm run build

# Build the Preview's web bundle into dist (dist/public is what the Worker serves).
preview-build: preview-css
    dx bundle --release --platform web --debug-symbols false --out-dir dist

# Seam 2's behavioural specs: computed styles, class merging, focus and ARIA on chromium, firefox
# and webkit. They run in the Playwright image of the `@playwright/test` version
# tests/browser/package-lock.json pins, which ships the browsers that release was tested against,
# so Docker has to be running. The rendering specs skip themselves here: they need the recording
# pass only `just check-browser` performs. Arguments go to `playwright test`.
[doc("Drive the built Preview (`just preview-build`) with the behavioural browser specs.")]
[positional-arguments]
test-browser *args:
    #!/usr/bin/env bash
    set -euo pipefail

    version="$(jq --raw-output --exit-status '.packages["node_modules/@playwright/test"].version' tests/browser/package-lock.json)"

    # Rootless Podman maps `--user` to a subordinate ID that cannot write to the checkout;
    # keep-id maps the caller's own instead. Docker has no such option and needs none.
    userns=()
    if docker version 2>/dev/null | grep -qi podman; then
        userns=(--userns=keep-id)
    fi

    docker run --rm --init \
        "${userns[@]}" \
        --platform linux/amd64 \
        --ipc=host \
        --volume "$PWD:/registry" \
        --workdir /registry/tests/browser \
        --user "$(id -u):$(id -g)" \
        --env HOME=/tmp \
        --env CI \
        --env DIST=/registry/dist/public \
        "mcr.microsoft.com/playwright:v$version-noble" \
        sh -c 'npm ci --no-audit --no-fund && exec npx playwright test "$@"' playwright "$@"

# The whole of Seam 2, screenshot comparisons included: builds the Preview at the base commit and
# at the change, and drives both in the pinned Playwright container, so Docker has to be running.
# Takes `--base <ref>`, `--reuse`, and arguments for `playwright test`; see the script.
[doc("Run the whole browser seam, rendering included, in the pinned container.")]
[positional-arguments]
check-browser *args:
    ./scripts/check-browser.sh "$@"

# Deploy the built Preview (`just preview-build`) to Cloudflare, with CLOUDFLARE_ACCOUNT_ID and
# CLOUDFLARE_API_TOKEN from the environment.
[doc("Deploy the built Preview to production.")]
preview-deploy:
    wrangler deploy

# Upload the built Preview (`just preview-build`) as a preview version under the `pr-<number>`
# alias, without deploying it, and print wrangler's version-upload entry (JSON, with `preview_url`
# and `preview_alias_url`). Needs the same environment as `preview-deploy`.
[doc("Upload the built Preview as a pull request version.")]
preview-upload pull_request commit:
    #!/usr/bin/env bash
    set -euo pipefail

    tag="$(cut -c1-7 <<<"{{ commit }}")"
    output="$(mktemp)"
    trap 'rm -f "$output"' EXIT

    WRANGLER_OUTPUT_FILE_PATH="$output" wrangler versions upload \
        --tag "$tag" \
        --message "Preview for PR #{{ pull_request }} ($tag)" \
        --preview-alias "pr-{{ pull_request }}" >&2

    jq --compact-output --exit-status 'select(.type == "version-upload")' "$output"
