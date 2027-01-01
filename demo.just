set lazy
set default-list
set ignore-comments

# Run the demo checks.
ci: clippy test build
    #!/usr/bin/env bash
    set -euo pipefail
    if ! devenv processes status demo:serve >/dev/null 2>&1; then
        devenv up -d demo:serve
        trap 'devenv down' EXIT
    fi
    devenv processes wait
    devenv shell -- just demo e2e

# The web target covers the demo without linking the desktop WebView.
clippy:
    cargo clippy --all-targets --features web --locked -- --deny warnings

[private]
install:
    npm ci --ignore-scripts

# Build the assets (Tailwind CSS and daisyUI).
build-assets: install css

[private]
css:
    npm exec -- tailwindcss -i style.css -o assets/style.css --minify

# Watch the compiled assets for changes.
watch-assets:
    npm exec -- tailwindcss -i style.css -o assets/style.css --minify --watch=always

# Serve the demo with hot reload locally and a release build in CI.
[env("CARGO_PROFILE_DEV_DEBUG", "0")]
[positional-arguments]
serve *args:
    dx serve --bin demo --features demo --platform web --interactive false --open false \
        --debug-symbols false ${CI:+--release} "$@"

# Stage the Nix-built site and any Worker modules for tests and deployment.
build:
    #!/usr/bin/env bash
    set -euo pipefail
    out=$(devenv build --no-tui outputs.demo | jq -er '."outputs.demo"')
    rm -rf dist
    cp -R "$out" dist
    chmod -R u+w dist

# Run the demo's native tests.
test: build-assets
    cargo test --bin demo --features web --locked

# Run the end-to-end tests against the running demo.
[working-directory: 'tests/browser']
[positional-arguments]
e2e *args:
    npm ci --ignore-scripts
    npm exec -- playwright test "$@"
