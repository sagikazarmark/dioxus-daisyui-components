{ config, pkgs, ... }:

{
  dotenv.enable = true;

  # The Preview's syntax highlighting compiles arborium's tree-sitter runtime
  # for wasm32, and `cc` needs a clang that targets it. Nix's wrapped clang
  # adds host flags a wasm target rejects, so this is the unwrapped one
  # (ADR-0033).
  env.CC_wasm32_unknown_unknown = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";
  env.CF_SEND_TELEMETRY = "false";
  env.WRANGLER_SEND_METRICS = "false";

  packages = with pkgs; [
    just
    jq

    cargo-audit
    cargo-deny
    cargo-release
    cargo-watch
  ];

  browsers.playwright = {
    enable = true;
    packageLock = ./tests/browser/package-lock.json;
  };

  # `dx`, wasm-bindgen and wasm-opt at the versions Cargo.lock pins.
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

  tasks."preview:assets" = {
    description = "Build the Preview's stylesheet";
    exec = "just build-assets";
  };

  processes = {
    "preview:assets" = {
      after = [ "preview:assets" ];
      exec = "just watch-assets";
    };

    "preview:serve" = {
      after = [ "devenv:processes:preview:assets@started" ];
      ports.http.allocate = 8080;
      exec = "just serve --port ${toString config.processes."preview:serve".ports.http.value}";
    };
  };
}
