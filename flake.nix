{
  # The Rust SDK for Logos modules (stepSDK-plan §7, R1). Everything a user runs is built here
  # (owner, 2026-11-23); cargo runs offline with the committed Cargo.lock, and the SDK has no
  # dependency beyond `std` (§3.1).
  description = "logos-sdk-rust: the Rust SDK for Logos modules";

  inputs = {
    # Core at ce16e2e: logos_types.h, the oracle vectors, and the Nim kit's decoder for the
    # differential run. Re-pinned to logos-sdk-nim after the lift (L-1). On framework.lan it is
    # passed with --override-input from the clone in ~/validate.
    logos-core-nim.url = "git+file:///Users/dlipicar/repos/logos-new-workspace/logos-core-nim?rev=ce16e2ea3fd00ee6349c8d2b48aaceaf64d52ff2";
    # [L-1] The same nixpkgs as core.
    nixpkgs.follows = "logos-core-nim/nixpkgs";
    # The revision N-3 and the SDK-0 spikes pinned.
    rust-overlay = {
      url = "github:oxalica/rust-overlay/8bbfc858c7b85f5e6ed6d6cc201ffcee1bb08a9b";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
      logos-core-nim,
    }:
    let
      inherit (nixpkgs) lib;
      systems = [
        "x86_64-linux"
        "aarch64-linux"
        "aarch64-darwin"
      ];
      forAllSystems = f: lib.genAttrs systems f;

      perSystem =
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
            overlays = [ rust-overlay.overlays.default ];
          };
          dylib = pkgs.stdenv.hostPlatform.extensions.sharedLibrary;

          # [G620] 1.100.0 builds and lints; 1.85.0 is the MSRV.
          toolchains = {
            "1.100.0" = pkgs.rust-bin.stable."1.100.0".minimal;
            "1.85.0" = pkgs.rust-bin.stable."1.85.0".minimal;
          };
          lintToolchain = pkgs.rust-bin.stable."1.100.0".minimal.override {
            extensions = [
              "clippy"
              "rustfmt"
            ];
          };

          src = lib.fileset.toSource {
            root = ./.;
            fileset = lib.fileset.unions [
              ./Cargo.toml
              ./Cargo.lock
              ./rustfmt.toml
              ./crates
              ./tools
              ./tests
            ];
          };

          core = logos-core-nim;
          header = "${core}/sdk/src/logos_sdk/testing/generated";
          vectors = "${core}/sdk/tests/vectors/cbor/decode.json";

          cargoDerivation =
            {
              name,
              toolchain,
              script,
              install ? "mkdir -p $out; cp report.txt $out/",
              extra ? [ ],
            }:
            pkgs.stdenv.mkDerivation {
              inherit name src;
              nativeBuildInputs = [ toolchain ] ++ extra;
              buildPhase = ''
                runHook preBuild
                export CARGO_HOME=$TMPDIR/cargo-home
                export CARGO_BUILD_JOBS=$NIX_BUILD_CORES CARGO_TARGET_DIR=target
                ${script}
                runHook postBuild
              '';
              installPhase = ''
                runHook preInstall
                ${install}
                runHook postInstall
              '';
            };

          # The workspace with one toolchain: its tests, debug and release, then the release
          # binaries the other checks run.
          workspace =
            version:
            cargoDerivation {
              name = "logos-sdk-rust-${version}";
              toolchain = toolchains.${version};
              script = ''
                {
                  echo "== rustc: $(rustc --version)"
                  echo "== cargo test --workspace (debug)"
                  cargo test --workspace --offline --locked 2>&1
                  echo "== cargo test --workspace --release"
                  cargo test --workspace --release --offline --locked 2>&1
                } > report.txt || { cat report.txt; exit 1; }
                cargo build --workspace --release --offline --locked
                grep -E '^test result|^== ' report.txt
              '';
              install = ''
                mkdir -p $out/bin $out/lib
                cp report.txt $out/
                cp target/release/sdk-checks $out/bin/
                cp target/release/libabi_probe${dylib} $out/lib/
              '';
            };

          built = lib.mapAttrs (v: _: workspace v) toolchains;

          # The C compiler's figures against Rust's, for every type, member and constant of
          # logos_types.h (stepSDK-plan §7.1, as spike 1).
          layout =
            version:
            pkgs.runCommandCC "logos-sdk-rust-layout-${version}" { } ''
              b=${built.${version}}/bin/sdk-checks
              $b layout-c > layout.c
              {
                echo "== cc: $(cc --version | head -1)"
                cc -std=c11 -Wall -Werror -I${header} -o layout layout.c 2>&1 \
                  && echo "ok   every _Static_assert holds"
                ./layout > c.txt
                $b layout-rust > rust.txt
                if diff c.txt rust.txt; then echo "ok   C and Rust agree on $(wc -l < c.txt) figures"; \
                  else echo "FAIL C and Rust differ"; fi
                $b layout-coverage ${header}/logos_types.h
              } 2>&1 | tee report.txt
              ! grep -q '^FAIL' report.txt && grep -q '^PASSED' report.txt
              mkdir -p $out
              cp report.txt layout.c c.txt $out/
            '';

          oracle = pkgs.runCommand "logos-sdk-rust-oracle" { } ''
            ${built."1.100.0"}/bin/sdk-checks oracle ${vectors} | tee report.txt
            mkdir -p $out
            cp report.txt $out/
          '';

          # The Nim kit's verdicts, from its own decoder inside core's lcn-gen derivation.
          kitVerdicts = core.packages.${system}.lcn-gen.overrideAttrs (old: {
            pname = "logos-sdk-rust-kit-verdicts";
            postUnpack = (old.postUnpack or "") + ''
              cp ${./nix/cbor_verdicts.nim} $sourceRoot/sdk/src/cbor_verdicts.nim
            '';
            buildPhase = ''
              runHook preBuild
              nim c -d:release --outdir:build/bin sdk/src/cbor_verdicts.nim
              runHook postBuild
            '';
            installPhase = "install -Dm755 build/bin/cbor_verdicts $out/bin/cbor_verdicts";
            meta.mainProgram = "cbor_verdicts";
          });

          # [IMPL] The seed and scale of the committed run; the inputs are data, regenerated.
          diffSeed = "20261126";
          diffScale = "1";
          differential = pkgs.runCommand "logos-sdk-rust-differential" { } ''
            b=${built."1.100.0"}/bin/sdk-checks
            $b diff-gen ${vectors} ${diffSeed} ${diffScale} > inputs.txt
            ${kitVerdicts}/bin/cbor_verdicts inputs.txt > kit.txt
            $b diff-run inputs.txt > ours.txt
            {
              echo "== seed ${diffSeed}, scale ${diffScale}; the kit's decoder at core ce16e2e"
              $b diff-compare inputs.txt ours.txt kit.txt
            } | tee report.txt
            grep -q '^PASSED' report.txt
            mkdir -p $out
            cp report.txt $out/
            ${pkgs.gzip}/bin/gzip -9 -c inputs.txt > $out/inputs.txt.gz
          '';

          abiHost =
            version:
            pkgs.runCommandCC "logos-sdk-rust-abi-host-${version}" { } ''
              cc -std=c11 -O1 -Wall -Werror -D_DEFAULT_SOURCE -I${header} -o abi_host \
                ${./tests/c/abi_host.c} -ldl -lpthread
              { echo "== rustc ${version}"; ./abi_host ${built.${version}}/lib/libabi_probe${dylib}; } \
                2> stderr.txt | tee report.txt
              grep -q '^PASSED' report.txt
              mkdir -p $out
              cp report.txt stderr.txt $out/
            '';

          fmt = cargoDerivation {
            name = "logos-sdk-rust-fmt";
            toolchain = lintToolchain;
            script = "cargo fmt --all --check 2>&1 | tee report.txt";
          };

          clippy = cargoDerivation {
            name = "logos-sdk-rust-clippy";
            toolchain = lintToolchain;
            script = ''
              cargo clippy --workspace --all-targets --offline --locked -- -D warnings 2>&1 | tee report.txt
            '';
          };
        in
        {
          inherit
            pkgs
            built
            kitVerdicts
            lintToolchain
            ;
          checks = {
            inherit
              fmt
              clippy
              oracle
              differential
              ;
            "test-1.100.0" = built."1.100.0";
            "test-1.85.0" = built."1.85.0";
            "layout-1.100.0" = layout "1.100.0";
            "layout-1.85.0" = layout "1.85.0";
            "abi-host-1.100.0" = abiHost "1.100.0";
            "abi-host-1.85.0" = abiHost "1.85.0";
          };
        };

      bySystem = forAllSystems perSystem;
    in
    {
      checks = forAllSystems (system: bySystem.${system}.checks);

      packages = forAllSystems (system: {
        default = bySystem.${system}.built."1.100.0";
        msrv = bySystem.${system}.built."1.85.0";
        kit-verdicts = bySystem.${system}.kitVerdicts;
      });

      devShells = forAllSystems (system: {
        default = bySystem.${system}.pkgs.mkShell {
          packages = [ bySystem.${system}.lintToolchain ];
        };
      });

      formatter = forAllSystems (system: bySystem.${system}.pkgs.nixfmt-rfc-style);
    };
}
