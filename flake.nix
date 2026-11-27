{
  # The Rust SDK for Logos modules (stepSDK-plan §7, R1 and R2). Everything a user runs is built here
  # (owner, 2026-11-23); cargo runs offline with the committed Cargo.lock, and the SDK has no
  # dependency beyond `std` (§3.1).
  description = "logos-sdk-rust: the Rust SDK for Logos modules";

  inputs = {
    # Core at SDK-1's 159ee44 (planning, for R2): logos_types.h, the oracle vectors, the
    # packaged descriptions and `lcn-gen describe`, and the Nim kit's decoder and validator for
    # the differential runs. Moved only on planning's word; re-pinned to logos-sdk-nim after the
    # lift (L-1). On framework.lan it is passed with --override-input from the clone in
    # ~/validate.
    logos-core-nim.url = "git+file:///Users/dlipicar/repos/logos-new-workspace/logos-core-nim?ref=sdk-1&rev=159ee4446c915bfdc34c2f9f39e761c2a8fd6c77";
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
          coreRev = "159ee44";
          header = "${core}/sdk/src/logos_sdk/testing/generated";
          vectors = "${core}/sdk/tests/vectors/cbor/decode.json";
          lcnGen = core.packages.${system}.lcn-gen;

          # [stepSDK-plan §7.1 R2] Every packaged description, as tests/goldens/stems.txt lists
          # them: the golden's header stem and the description's path in core.
          stems = map (
            line:
            let
              f = lib.splitString " " line;
            in
            {
              stem = builtins.elemAt f 0;
              path = builtins.elemAt f 1;
            }
          ) (lib.filter (l: l != "") (lib.splitString "\n" (builtins.readFile ./tests/goldens/stems.txt)));
          bindings = [
            "beacon_module"
            "coverage_module"
            "fetch_fake_module"
            "gauge_module"
            "idle_module"
            "ledger_module"
            "logos_runtime_control"
            "meter_module"
            "metrics_only_module"
            "quiet_module"
            "sensor_module"
            "shapes_module"
            "tally_module"
            "tuner_module"
          ];

          # Every description by its stem, `<stem>.lcnbd`, as core commits it; the format's own
          # (G602) among them.
          descriptions = pkgs.runCommand "logos-sdk-rust-descriptions" { } (
            "mkdir -p $out\n"
            + lib.concatMapStrings (s: "cp ${core}/${s.path} $out/${s.stem}.lcnbd\n") stems
          );

          # R2's Nim side: the contract headers and the kit's validator verdicts
          # (nix/desc_tools.nim), built inside core's lcn-gen derivation as the decoder's are.
          descTools = lcnGen.overrideAttrs (old: {
            pname = "logos-sdk-rust-desc-tools";
            postUnpack = (old.postUnpack or "") + ''
              cp ${./nix/desc_tools.nim} $sourceRoot/sdk/src/desc_tools.nim
            '';
            buildPhase = ''
              runHook preBuild
              nim c -d:release --outdir:build/bin sdk/src/desc_tools.nim
              runHook postBuild
            '';
            installPhase = "install -Dm755 build/bin/desc_tools $out/bin/desc_tools";
            meta.mainProgram = "desc_tools";
          });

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
                # [G603] The rendered goldens build without a warning in both editions.
                export RUSTFLAGS="-D warnings"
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
                # The libraries the staticlib needs, for the export check's links.
                cargo rustc -p goldens --lib --release --offline --locked -- \
                  --print native-static-libs 2> native.txt
                grep -E '^test result|^== ' report.txt
              '';
              install = ''
                mkdir -p $out/bin $out/lib
                cp report.txt $out/
                cp target/release/sdk-checks $out/bin/
                cp target/release/libabi_probe${dylib} $out/lib/
                cp target/release/libgoldens${dylib} target/release/libgoldens.a $out/lib/
                sed -n 's/.*native-static-libs: //p' native.txt | tail -1 > $out/lib/goldens-native-libs.txt
                test -s $out/lib/goldens-native-libs.txt
              '';
            };

          built = lib.mapAttrs (v: _: workspace v) toolchains;

          # The renderer alone, which the goldens' crates need nothing of.
          gen = cargoDerivation {
            name = "logos-sdk-gen";
            toolchain = toolchains."1.100.0";
            script = "cargo build -p logos-sdk-gen --release --offline --locked";
            install = "install -Dm755 target/release/logos-sdk-gen $out/bin/logos-sdk-gen";
          };

          # Everything the renderer writes from the packaged descriptions: the goldens, the
          # --sdk-path golden, the SDK's common types and the generated description reader.
          rendered = pkgs.runCommand "logos-sdk-rust-rendered" { } (
            ''
              g=${gen}/bin/logos-sdk-gen
              d=${descriptions}
              mkdir -p $out/goldens
            ''
            + lib.concatMapStrings (s: "$g render --out $out/goldens/${s.stem} $d/${s.stem}.lcnbd\n") stems
            + ''
              $g render --out sdk-path --sdk-path ::sdk_reexport::sdk $d/shapes_module.lcnbd
              mkdir -p $out/sdk-path
              cp sdk-path/shapes_module_types.rs sdk-path/shapes_module_probe.rs sdk-path/shapes_module_module.rs \
                $out/sdk-path/
              $g render --out sdk --sdk-path crate $d/logos.lcnbd
              install -Dm644 sdk/logos_types.rs $out/sdk/logos_types.rs
              install -Dm644 $out/goldens/lcn_NS_description/lcn_NS_description_types.rs \
                $out/gen/lcn_NS_description_types.rs
            ''
          );

          # [stepSDK-plan §7.1 R2] The committed output is what the renderer writes, the
          # generated reader renders itself (G602's fixpoint), the SDK's common description is
          # core's, every description is current, and each module's export lists are the kit's.
          goldensCurrent = pkgs.runCommand "logos-sdk-rust-goldens-current" { } ''
            r=${rendered}
            same() { if diff -r "$1" "$2" > d.txt; then echo "ok   $3"; else echo "FAIL $3"; head -40 d.txt; fi; }
            {
              echo "== core ${coreRev}; lcn-gen: $(${lcnGen}/bin/lcn-gen --version)"
              same $r/goldens ${./tests/goldens/rendered} "every golden is what the renderer writes"
              same $r/sdk-path ${./tests/sdk-path/rendered} "the --sdk-path golden"
              same $r/sdk/logos_types.rs ${./crates/logos-sdk/src/generated/logos_types.rs} \
                "the SDK's common types"
              same $r/gen/lcn_NS_description_types.rs \
                ${./crates/logos-sdk-gen/src/generated/lcn_NS_description_types.rs} \
                "the description reader renders itself (G602)"
              same ${./crates/logos-sdk/src/generated/logos_common.lcnbd} \
                ${core}/sdk/src/logos_sdk/codegen/logos_common.lcnbd "the SDK ships core's common description"
              for f in ${descriptions}/*.lcnbd; do
                if ${lcnGen}/bin/lcn-gen describe --check:$f > c.txt 2>&1; then
                  echo "ok   $(basename $f) is a current description"
                else echo "FAIL $(basename $f)"; cat c.txt; fi
              done
              ${lib.concatMapStrings (
                b:
                let
                  s = lib.findFirst (x: x.stem == b) null stems;
                  kit = "${core}/${dirOf s.path}/${b}_kit";
                in
                ''
                  if [ -e ${kit}.exports ]; then
                    # The kit's lists, less the `_MODULE_async_api` the description names apart
                    # (`binding.async_api`): the format leaves that symbol to the SDK.
                    a=$(${descTools}/bin/desc_tools binding ${descriptions}/${b}.lcnbd | sed -n 's/^async //p')
                    same <(tail -n +2 ${kit}.exports | grep -vxF "_$a") <(tail -n +2 $r/goldens/${b}/${b}.exports) \
                      "${b}.exports: the kit's symbols, less its async_api"
                    same <(tail -n +2 ${kit}.map | grep -vxF "    $a;") <(tail -n +2 $r/goldens/${b}/${b}.map) \
                      "${b}.map: the kit's symbols, less its async_api"
                  fi
                ''
              ) bindings}
            } 2>&1 | tee report.txt
            if grep -q '^FAIL' report.txt; then exit 1; fi
            mkdir -p $out
            cp report.txt $out/
          '';

          # [stepSDK-plan §6.4] Each golden's C probe, compiled against the contract header
          # the description describes (desc_tools headers; core's logos_types.h for the common
          # schema), prints what its Rust probe prints.
          goldenLayout =
            version:
            pkgs.runCommandCC "logos-sdk-rust-golden-layout-${version}" { } (
              ''
                b=${built.${version}}/bin/sdk-checks
                inc="-I${header} -I${core}/sdk/tests/generated -I${core}/sdk/src/logos_sdk/contracts/generated -I${core}/sdk/src/logos_sdk/kit"
                {
                echo "== cc: $(cc --version | head -1); rustc ${version}; core ${coreRev}"
              ''
              + lib.concatMapStrings (s: ''
                mkdir -p h/${s.stem}
                ${lib.optionalString (s.stem != "logos") "${descTools}/bin/desc_tools headers ${descriptions}/${s.stem}.lcnbd h/${s.stem}"}
                if cc -std=c11 -Wall -Werror -Ih/${s.stem} $inc -o probe ${./tests/goldens/rendered}/${s.stem}/${s.stem}_probe.c 2> cc.txt; then
                  ./probe > c.txt
                  $b layout-of ${s.stem} > rust.txt
                  if diff c.txt rust.txt > d.txt; then echo "ok   ${s.stem}: C and Rust agree on $(wc -l < c.txt) figures"
                  else echo "FAIL ${s.stem}: C and Rust differ"; head -40 d.txt; fi
                else echo "FAIL ${s.stem}: the C probe does not compile"; head -40 cc.txt; fi
              '') stems
              + ''
                } 2>&1 | tee report.txt
                if grep -q '^FAIL' report.txt; then exit 1; fi
                mkdir -p $out
                cp report.txt $out/
              ''
            );

          # [planning's ruling for R2, 2026-11-26] Each binding's module library, linked from the
          # goldens' staticlib with its rendered export list applied, exports exactly that list;
          # rustc's own cdylib exports the lists' union and nothing else; and through dlopen,
          # `_MODULE_name` and `_MODULE_call_surface` return the description's data (read by the
          # kit: desc_tools binding) and `_MODULE_init` reaches the stub hooks.
          exportsCheck =
            version:
            let
              darwin = pkgs.stdenv.hostPlatform.isDarwin;
              # On macOS, the stdenv's cctools `nm`: GNU nm counts a Mach-O private external
              # (a symbol the export list hid) as global, so it would list every hidden symbol.
              symbols =
                f:
                if darwin then
                  "nm -gU ${f} | awk '{print $3}' | sed 's/^_//'"
                else
                  "nm -D --defined-only ${f} | awk '{print $3}'";
              listFlag =
                b:
                if darwin then
                  "-Wl,-exported_symbols_list,$g/${b}/${b}.exports"
                else
                  "-Wl,--version-script=$g/${b}/${b}.map";
              undefined = if darwin then "-Wl,-u,_" else "-Wl,-u,";
            in
            pkgs.runCommandCC "logos-sdk-rust-exports-${version}" {
              nativeBuildInputs = lib.optional (!darwin) pkgs.binutils;
            } (
              ''
                lib=${built.${version}}/lib
                g=${./tests/goldens/rendered}
                native=$(cat $lib/goldens-native-libs.txt)
                listed() { sed -n 's/^    \(.*\);$/\1/p' "$@"; }
                cc -std=c11 -Wall -Werror -I${header} -o host ${./tests/c/exports_host.c} ${lib.optionalString (!darwin) "-ldl"}
                {
                echo "== rustc ${version}; core ${coreRev}"
                ${symbols "$lib/libgoldens${dylib}"} | sort > cdylib.txt
                listed ${lib.concatMapStringsSep " " (b: "$g/${b}/${b}.map") bindings} | sort > want.txt
                if diff want.txt cdylib.txt > d.txt; then
                  echo "ok   the cdylib exports the $(wc -l < want.txt) symbols of the ${toString (builtins.length bindings)} export lists, and nothing else"
                else echo "FAIL the cdylib's exports are not the export lists' union"; head -40 d.txt; fi
              ''
              + lib.concatMapStrings (b: ''
                syms=$(listed $g/${b}/${b}.map)
                us=""; for x in $syms; do us="$us ${undefined}$x"; done
                if cc -shared -o lib${b}${dylib} ${listFlag b} $us $lib/libgoldens.a $native 2> ld.txt; then
                  ${symbols "lib${b}${dylib}"} | sort > got.txt
                  echo "$syms" | sort > want.txt
                  if diff want.txt got.txt > d.txt; then echo "ok   ${b}: exports exactly its $(wc -l < want.txt) listed symbols"
                  else echo "FAIL ${b}: its exports are not its list"; head -20 d.txt; fi
                  ${descTools}/bin/desc_tools binding ${descriptions}/${b}.lcnbd > bd.txt
                  module=$(sed -n 's/^module //p' bd.txt); prefix=$(sed -n 's/^prefix //p' bd.txt)
                  surface=$(sed -n 's/^surface //p' bd.txt)
                  hr=0; ./host ./lib${b}${dylib} "$prefix" "$module" "$surface" > host.txt 2>&1 || hr=$?
                  sed -n -e 's/^ok   /ok   ${b}: /p' -e 's/^FAIL /FAIL ${b}: /p' host.txt
                  if [ $hr != 0 ]; then echo "FAIL ${b}: the host exits $hr"; fi
                else echo "FAIL ${b}: the module library does not link"; head -20 ld.txt; fi
              '') bindings
              + ''
                } 2>&1 | tee report.txt
                if grep -q '^FAIL' report.txt; then exit 1; fi
                mkdir -p $out
                cp report.txt $out/
              ''
            );

          # [IMPL] The validator differential's seed and scale; the inputs are data, regenerated.
          valSeed = "20261127";
          valPer = "300";
          validators = pkgs.runCommand "logos-sdk-rust-validators" { } ''
            b=${built."1.100.0"}/bin/sdk-checks
            $b val-gen ${descriptions} ${valSeed} ${valPer} > inputs.txt
            ${descTools}/bin/desc_tools verdicts inputs.txt > kit.txt
            rt=0; $b val-run inputs.txt > ours.txt 2> roundtrip.txt || rt=$?
            {
              echo "== seed ${valSeed}, ${valPer} per declaration; the kit's validator at core ${coreRev}"
              $b val-compare inputs.txt ours.txt kit.txt
              cat roundtrip.txt
              if [ $rt = 0 ]; then echo "ok   every value the schema accepts round-trips"; else echo "FAIL round trips"; fi
            } | tee report.txt
            if grep -q '^FAIL' report.txt; then exit 1; fi
            grep -q '^PASSED' report.txt
            mkdir -p $out
            cp report.txt $out/
            ${pkgs.gzip}/bin/gzip -9 -c inputs.txt > $out/inputs.txt.gz
          '';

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
              if grep -q '^FAIL' report.txt; then exit 1; fi
              grep -q '^PASSED' report.txt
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
            gen
            descriptions
            descTools
            rendered
            ;
          checks = {
            inherit
              fmt
              clippy
              oracle
              differential
              goldensCurrent
              validators
              ;
            "test-1.100.0" = built."1.100.0";
            "test-1.85.0" = built."1.85.0";
            "layout-1.100.0" = layout "1.100.0";
            "layout-1.85.0" = layout "1.85.0";
            "abi-host-1.100.0" = abiHost "1.100.0";
            "abi-host-1.85.0" = abiHost "1.85.0";
            "golden-layout-1.100.0" = goldenLayout "1.100.0";
            "golden-layout-1.85.0" = goldenLayout "1.85.0";
            "exports-1.100.0" = exportsCheck "1.100.0";
            "exports-1.85.0" = exportsCheck "1.85.0";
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
        logos-sdk-gen = bySystem.${system}.gen;
        descriptions = bySystem.${system}.descriptions;
        desc-tools = bySystem.${system}.descTools;
        rendered = bySystem.${system}.rendered;
      });

      devShells = forAllSystems (system: {
        default = bySystem.${system}.pkgs.mkShell {
          packages = [ bySystem.${system}.lintToolchain ];
        };
      });

      formatter = forAllSystems (system: bySystem.${system}.pkgs.nixfmt-rfc-style);
    };
}
