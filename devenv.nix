{ pkgs, ... }:

{
  imports = [ ./demo/_devenv.nix ];

  dotenv.enable = true;

  # The demo's syntax highlighting compiles arborium's tree-sitter runtime
  # for wasm32, and `cc` needs a clang that targets it. Nix's wrapped clang
  # adds host flags a wasm target rejects, so this is the unwrapped one
  # (ADR-0033).
  env.CC_wasm32_unknown_unknown = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";

  packages = with pkgs; [
    just
    jq

    cargo-audit
    cargo-deny
    cargo-release
    cargo-watch
  ];

  languages = {
    rust = {
      enable = true;
      channel = "stable";
      targets = [ "wasm32-unknown-unknown" ];

      lld.enable = true;
    };
  };
}
