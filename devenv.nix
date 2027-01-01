{ config, pkgs, ... }:

let
  demoPort = toString config.processes."demo:serve".ports.http.value;
in
{
  cachix.pull = [ "sagikazarmark-ci" ];
  dotenv.enable = true;

  env = {
    # The demo's syntax highlighting compiles arborium's tree-sitter runtime
    # for wasm32, and `cc` needs a clang that targets it. Nix's wrapped clang
    # adds host flags a wasm target rejects, so this is the unwrapped one
    # (ADR-0033).
    CC_wasm32_unknown_unknown = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";
    PLAYWRIGHT_BASE_URL = "http://127.0.0.1:${demoPort}";

    CF_SEND_TELEMETRY = "false";
    WRANGLER_SEND_METRICS = "false";
  };

  packages = with pkgs; [
    just
    actionlint
    jq

    cargo-audit
    cargo-deny
    cargo-release
    cargo-watch
  ];

  browsers = {
    lightpanda = {
      enable = true;
      serve.enable = true;
      serve.protocols = [ "cdp" ];
    };

    playwright = {
      enable = true;
      packageLock = ./tests/browser/package-lock.json;
    };
  };

  dioxus = {
    enable = true;
    cargoLock = ./Cargo.lock;
  };

  languages = {
    rust = {
      enable = true;
      channel = "stable";
      targets = [ "wasm32-unknown-unknown" ];

      lld.enable = true;
    };

    javascript = {
      enable = true;
      npm.enable = true;
    };
  };

  tasks."demo:assets" = {
    description = "Build the demo's stylesheet";
    exec = "just demo build-assets";
  };

  processes = {
    "demo:assets" = {
      after = [ "demo:assets" ];
      exec = "just demo watch-assets";
    };

    "demo:serve" = {
      after = [ "devenv:processes:demo:assets@started" ];
      ports.http.allocate = 8080;
      exec = "just demo serve --port ${demoPort}";
    };
  };

  outputs.demo = import ./demo.nix { inherit config pkgs; };
}
