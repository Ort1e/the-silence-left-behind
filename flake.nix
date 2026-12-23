{
  description = "The Silence Left Behind: card-duel deck-building roguelike (rules engine, CLI, design tools)";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    # The crates use Rust edition 2024; rust-overlay pins a recent stable toolchain.
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
          overlays = [ (import rust-overlay) ];
        };

        toolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "rust-analyzer" "clippy" "rustfmt" "llvm-tools-preview" ];
          # Release archives (crates/releaser): `cargo zigbuild` for Windows and portable Linux builds.
          # wasm32: the web build (`releaser web`).
          targets = [ "x86_64-pc-windows-gnu" "wasm32-unknown-unknown" ];
        };

        # Loaded at run time by the game window (winit + Vulkan).
        clientLibs = with pkgs; [
          vulkan-loader
          libxkbcommon
          wayland
          libx11
          libxcursor
          libxi
          libxrandr
          alsa-lib # sound (cpal's ALSA backend; WSLg is reached through PulseAudio instead)
          udev # controllers (gilrs): libudev
        ];

        mingw = pkgs.pkgsCross.mingw-msvcrt-x86_64;

        rustPlatform = pkgs.makeRustPlatform {
          cargo = toolchain;
          rustc = toolchain;
        };

        # Builds the CLI, the game window and the dev tools. The game data is installed next to them and
        # found through $THE_SILENCE_LEFT_BEHIND_DATA, so the binaries work from anywhere.
        the-silence-left-behind = rustPlatform.buildRustPackage {
          pname = "the-silence-left-behind";
          version = "0.1.0";
          src = pkgs.lib.cleanSourceWith {
            src = ./.;
            filter = path: type:
              # Cargo's build folders only: a source file like `effects/targets.rs` must stay.
              !(type == "directory" && baseNameOf path == "target") && !(pkgs.lib.hasSuffix ".zip" path);
          };
          cargoLock.lockFile = ./Cargo.lock;
          nativeBuildInputs = [ pkgs.makeWrapper pkgs.pkg-config ];
          buildInputs = [ pkgs.alsa-lib pkgs.udev ];
          cargoBuildFlags = [ "-p" "client" "-p" "devtools" ];
          cargoTestFlags = [ "--workspace" ];

          postInstall = ''
            mkdir -p $out/share/the-silence-left-behind
            cp -r data $out/share/the-silence-left-behind/data
            wrapProgram $out/bin/devtools \
              --set-default THE_SILENCE_LEFT_BEHIND_DATA $out/share/the-silence-left-behind/data
            wrapProgram $out/bin/client \
              --set-default THE_SILENCE_LEFT_BEHIND_DATA $out/share/the-silence-left-behind/data \
              --prefix LD_LIBRARY_PATH : ${pkgs.lib.makeLibraryPath clientLibs}
            ln -s $out/bin/client $out/bin/the-silence-left-behind
          '';

          meta = {
            description = "The Silence Left Behind prototype: play a fight in a game window and balance cards";
            mainProgram = "the-silence-left-behind";
          };
        };
      in
      {
        packages.default = the-silence-left-behind;

        apps = {
          # nix run [-- seed]       -> the game window
          default = flake-utils.lib.mkApp { drv = the-silence-left-behind; name = "client"; };
          # nix run .#devtools -- check | describe | cards | sim | replay
          devtools = flake-utils.lib.mkApp { drv = the-silence-left-behind; name = "devtools"; };
          # nix run .#client [-- seed]  -> the game window
          client = flake-utils.lib.mkApp { drv = the-silence-left-behind; name = "client"; };
        };

        checks.default = the-silence-left-behind; # cargo test runs during the build

        devShells.default = pkgs.mkShell {
          packages = [
            toolchain
            pkgs.cargo-watch
            pkgs.cargo-llvm-cov # what the rule scenarios reach (crates/duel_core/scenarios/coverage.sh)
            pkgs.cargo-zigbuild # cross builds for releases (see README "Releases and branches")
            pkgs.zig
            mingw.stdenv.cc # Windows release builds (x86_64-pc-windows-gnu)
            mingw.stdenv.cc.bintools # dlltool
            pkgs.wasm-bindgen-cli_0_2_130 # web build: same version as wasm-bindgen in crates/client/Cargo.toml
            pkgs.binaryen # wasm-opt
            pkgs.zip
            pkgs.gh # GitHub CLI: release runs (gh run list / rerun / watch), gh release view
            pkgs.pkg-config # sound and controllers: alsa-sys and libudev-sys find their libraries through it
            pkgs.alsa-lib
            pkgs.udev
            # The device pass (packaging/device-pass/): scripted phone-size checks
            # of the web build in headless Chromium, driven by plain Node over CDP.
            pkgs.nodejs
            pkgs.chromium
          ];
          LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath clientLibs;
          # Windows release builds link with MinGW (zig's MinGW lacks libsynchronization).
          CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "${mingw.stdenv.cc}/bin/x86_64-w64-mingw32-cc";
          CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS = "-L native=${mingw.windows.pthreads}/lib";
          shellHook = ''
            # mingw's setup hook exports its own CC / AR...: keep them for the Windows target only,
            # or native C code (blake3) is built for Windows and the Linux link fails.
            unset CC CXX LD NM RANLIB AR
            export CC_x86_64_pc_windows_gnu=x86_64-w64-mingw32-gcc AR_x86_64_pc_windows_gnu=x86_64-w64-mingw32-ar
            echo "The Silence Left Behind dev shell: cargo run -p client | cargo run -p devtools -- check | cargo test"
          '';
        };

        # The sampling study of the balance (crates/devtools/lab/README.md).
        devShells.lab = pkgs.mkShell {
          packages = [ (pkgs.python313.withPackages (ps: [ ps.numpy ps.scikit-learn ])) ];
        };

        formatter = pkgs.nixpkgs-fmt;
      });
}
