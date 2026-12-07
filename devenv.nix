{ config, pkgs, ... }:

{
  dotenv.enable = true;

  # The Preview's syntax highlighting compiles arborium's tree-sitter runtime
  # for wasm32, and `cc` needs a clang that targets it. Nix's wrapped clang
  # adds host flags a wasm target rejects, so this is the unwrapped one
  # (ADR-0033).
  env.CC_wasm32_unknown_unknown = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";

  packages = with pkgs; [
    just
    jq

    lld
    cargo-audit
    cargo-deny
    cargo-release
    cargo-watch
  ];

  # `dx`, wasm-bindgen and wasm-opt at the versions Cargo.lock pins.
  # `devenv up` serves the Preview with hot reload (process `dioxus`), next to
  # the stylesheet watcher (process `preview-css`).
  dioxus = {
    enable = true;

    cargoLock = ./Cargo.lock;

    serve = {
      enable = true;
      extraArgs = [
        "--platform"
        "web"
      ];
    };
  };

  processes.preview-css = {
    exec = "npm ci && exec npm run watch";
    cwd = config.devenv.root;
  };

  # Deploys the Preview (`just preview-deploy`, `just preview-upload`).
  wrangler.enable = true;

  languages = {
    rust = {
      enable = true;
      channel = "stable";
      targets = [ "wasm32-unknown-unknown" ];
    };

    javascript = {
      enable = true;

      npm.enable = true;
    };

    tailwindcss = {
      enable = true;
    };
  };
}
