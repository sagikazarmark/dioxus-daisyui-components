{ config, pkgs }:

let
  common = {
    src = pkgs.lib.fileset.toSource {
      root = ./.;
      fileset = pkgs.lib.fileset.unions [
        ./Cargo.lock
        ./Cargo.toml
        ./Dioxus.toml
        ./README.md
        ./assets
        ./component.json
        ./package.json
        ./scripts
        ./index.html
        ./src
        ./style.css
      ];
    };
    env.CC_wasm32_unknown_unknown = "${pkgs.llvmPackages.clang-unwrapped}/bin/clang";
    cargoLock = { lockFile = ./Cargo.lock; allowBuiltinFetchGit = true; };
  };
  modules = pkgs.importNpmLock.buildNodeModules {
    npmRoot = ./.;
    inherit (pkgs) nodejs;
    derivationArgs.npmFlags = [ "--ignore-scripts" ];
  };
  web = config.dioxus.import ./. (common // {
    dxFlags = [ "--locked" "--debug-symbols" "false" ];
    preBuild = ''
      ln -s ${modules}/node_modules node_modules
      node_modules/.bin/tailwindcss -i style.css -o assets/style.css --minify
    '';
  });
in
web
