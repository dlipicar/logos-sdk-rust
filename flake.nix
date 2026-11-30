{
  # The Rust SDK for Logos modules (stepSDK-plan §7, R1 and R2). Everything a user runs is built here
  # (owner, 2026-11-23); cargo runs offline with the committed Cargo.lock, and the SDK has no
  # dependency beyond `std` (§3.1).
  description = "logos-sdk-rust: the Rust SDK for Logos modules";

  inputs = {
    # Language-neutral SDK common package (dlipicar/logos-sdk-common): logos_types.h, the oracle
    # vectors, the packaged descriptions, canonical export lists, `lcn-common describe`, and the
    # reference decoder and validator for the differential runs.
    logos-sdk-common.url = "github:dlipicar/logos-sdk-common";
    # [L-1] The same nixpkgs as logos-sdk-common.
    nixpkgs.follows = "logos-sdk-common/nixpkgs";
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
      logos-sdk-common,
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

          common = logos-sdk-common;
          commonRev = common.shortRev or "dirty";
          header = "${common}/logos_sdk_common/testing/generated";
          vectors = "${common}/tests/vectors/cbor/decode.json";
          lcnCommon = common.packages.${system}.lcn-common;
          lcnConform = common.packages.${system}.lcn-conform;

          # [stepSDK-plan §7.1 R2] Every packaged description, as tests/goldens/stems.txt lists
          # them: the golden's header stem and the description's path in logos-sdk-common.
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
            "conform_probe_module"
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

          # Every description by its stem, `<stem>.lcnbd`, as logos-sdk-common commits it; the
          # format's own (G602) among them.
          descriptions = pkgs.runCommand "logos-sdk-rust-descriptions" { } (
            "mkdir -p $out\n"
            + lib.concatMapStrings (s: "cp ${common}/${s.path} $out/${s.stem}.lcnbd\n") stems
          );

          # R2's Nim side: the contract headers and the reference validator verdicts
          # (nix/desc_tools.nim), built inside logos-sdk-common's lcn-common derivation as the
          # decoder's are.
          descTools = lcnCommon.overrideAttrs (old: {
            pname = "logos-sdk-rust-desc-tools";
            postUnpack = (old.postUnpack or "") + ''
              cp ${./nix/desc_tools.nim} $sourceRoot/desc_tools.nim
            '';
            buildPhase = ''
              runHook preBuild
              nim c -d:release --outdir:build/bin desc_tools.nim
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
                for m in meter_module sensor_module shapes_module tuner_module metrics_only_module idle_module coverage_module conform_probe_module watch_module; do
                  cp target/release/lib''${m}${dylib} $out/lib/
                done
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
              cp sdk-path/shapes_module_types.rs sdk-path/shapes_module_probe.rs sdk-path/shapes_module_module.rs sdk-path/shapes_module_provider.rs sdk-path/shapes_module_client.rs \
                $out/sdk-path/
              $g render --out sdk --sdk-path crate $d/logos.lcnbd
              $g render --out sdk-rc --sdk-path crate $d/logos_runtime_control.lcnbd
              $g render --async-api --out async-probe $d/conform_probe_module.lcnbd
              $g render --async-api --out async-sensor $d/sensor_module.lcnbd
              install -Dm644 sdk/logos_types.rs $out/sdk/logos_types.rs
              install -Dm644 sdk-rc/logos_runtime_control_types.rs $out/sdk/logos_runtime_control_types.rs
              install -Dm644 async-probe/conform_probe_module_module.rs $out/async/conform_probe_module_module.rs
              install -Dm644 async-sensor/sensor_module_module.rs $out/async/sensor_module_module.rs
              install -Dm644 $out/goldens/lcn_NS_description/lcn_NS_description_types.rs \
                $out/gen/lcn_NS_description_types.rs
            ''
          );

          # [stepSDK-plan §7.1 R2] The committed output is what the renderer writes, the
          # generated reader renders itself (G602's fixpoint), the SDK's common description is
          # logos-sdk-common's, every description is current, and each module's export lists match
          # logos-sdk-common's canonical language-neutral export lists (fail-closed).
          goldensCurrent = pkgs.runCommand "logos-sdk-rust-goldens-current" { } ''
            r=${rendered}
            same() { if diff -r "$1" "$2" > d.txt; then echo "ok   $3"; else echo "FAIL $3"; head -40 d.txt; fi; }
            {
              echo "== common ${commonRev}; lcn-common: $(${lcnCommon}/bin/lcn-common --version)"
              same $r/goldens ${./tests/goldens/rendered} "every golden is what the renderer writes"
              same $r/sdk-path ${./tests/sdk-path/rendered} "the --sdk-path golden"
              same $r/sdk/logos_types.rs ${./crates/logos-sdk/src/generated/logos_types.rs} \
                "the SDK's common types"
              same $r/sdk/logos_runtime_control_types.rs ${./crates/logos-sdk/src/generated/logos_runtime_control_types.rs} \
                "the SDK's Runtime Control types"
              same $r/async/conform_probe_module_module.rs ${./tests/modules/conform-probe-module/src/generated/conform_probe_module_module.rs} \
                "conform_probe_module --async-api exports"
              same $r/async/sensor_module_module.rs ${./tests/modules/sensor-module/src/generated/sensor_module_module.rs} \
                "sensor_module --async-api exports"
              same $r/gen/lcn_NS_description_types.rs \
                ${./crates/logos-sdk-gen/src/generated/lcn_NS_description_types.rs} \
                "the description reader renders itself (G602)"
              same ${./crates/logos-sdk/src/generated/logos_common.lcnbd} \
                ${common}/logos_sdk_common/codegen/logos_common.lcnbd "the SDK ships logos-sdk-common's common description"
              for f in ${descriptions}/*.lcnbd; do
                if ${lcnCommon}/bin/lcn-common describe --check:$f > c.txt 2>&1; then
                  echo "ok   $(basename $f) is a current description"
                else echo "FAIL $(basename $f)"; cat c.txt; fi
              done
              ${lib.concatMapStrings (
                b:
                let
                  s = lib.findFirst (x: x.stem == b) null stems;
                  canonical = "${common}/${dirOf s.path}/${b}";
                in
                ''
                  test -e ${canonical}.exports || { echo "FAIL ${b}.exports missing in logos-sdk-common"; }
                  test -e ${canonical}.map || { echo "FAIL ${b}.map missing in logos-sdk-common"; }
                  same <(tail -n +2 ${canonical}.exports) <(tail -n +2 $r/goldens/${b}/${b}.exports) \
                    "${b}.exports: matches logos-sdk-common's canonical symbols"
                  same <(tail -n +2 ${canonical}.map) <(tail -n +2 $r/goldens/${b}/${b}.map) \
                    "${b}.map: matches logos-sdk-common's canonical symbols"
                ''
              ) bindings}
            } 2>&1 | tee report.txt
            if grep -q '^FAIL' report.txt; then exit 1; fi
            mkdir -p $out
            cp report.txt $out/
          '';

          # [stepSDK-plan §6.4] Each golden's C probe, compiled against the contract header
          # the description describes (desc_tools headers; logos-sdk-common's logos_types.h for the
          # common schema), prints what its Rust probe prints.
          goldenLayout =
            version:
            pkgs.runCommandCC "logos-sdk-rust-golden-layout-${version}" { } (
              ''
                b=${built.${version}}/bin/sdk-checks
                inc="-I${header} -I${common}/tests/generated -I${common}/logos_sdk_common/contracts/generated -I${common}/logos_sdk_common/contracts"
                {
                echo "== cc: $(cc --version | head -1); rustc ${version}; common ${commonRev}"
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
                echo "== rustc ${version}; common ${commonRev}"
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
              echo "== seed ${valSeed}, ${valPer} per declaration; the reference validator at common ${commonRev}"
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

          # The reference decoder's verdicts, built inside logos-sdk-common's lcn-common derivation.
          kitVerdicts = lcnCommon.overrideAttrs (old: {
            pname = "logos-sdk-rust-kit-verdicts";
            postUnpack = (old.postUnpack or "") + ''
              cp ${./nix/cbor_verdicts.nim} $sourceRoot/cbor_verdicts.nim
            '';
            buildPhase = ''
              runHook preBuild
              nim c -d:release --outdir:build/bin cbor_verdicts.nim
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

          conform =
            version:
            pkgs.runCommand "logos-sdk-rust-conform-${version}" { } ''
              set -euo pipefail
              c=${lcnConform}/bin/lcn-conform
              lib=${built.${version}}/lib
              d=${descriptions}
              {
                echo "== rustc ${version}; common ${commonRev}"
                for m in meter_module sensor_module shapes_module metrics_only_module idle_module coverage_module conform_probe_module; do
                  echo "== check $m"
                  $c check "$lib/lib''${m}${dylib}" --module:"$m" --desc:"$d/''${m}.lcnbd"
                done
                echo "== coload meter_module + sensor_module"
                $c coload "$lib/libmeter_module${dylib}" --module-a:meter_module \
                  "$lib/libsensor_module${dylib}" --module-b:sensor_module
                echo "== consumer watch_module -> meter_module (all 5 orders + G339 1024 bound)"
                $c consumer "$lib/libwatch_module${dylib}" --module:watch_module \
                  --provider:"$lib/libmeter_module${dylib}" --provider-module:meter_module \
                  --delivery-bound
              } 2>&1 | tee report.txt
              mkdir -p $out
              cp report.txt $out/
            '';

          logosModuleCheck = pkgs.writeScriptBin "logos-module-check" ''
            #!${pkgs.python3}/bin/python3
            ${builtins.readFile ./tools/logos-module-check.py}
          '';

          logosRustLint = pkgs.writeScriptBin "logos-rust-lint" ''
            #!${pkgs.python3}/bin/python3
            ${builtins.readFile ./tools/logos-rust-lint.py}
          '';

          mkLogosRustModule = import ./nix/mkLogosRustModule.nix {
            inherit
              pkgs
              lcnConform
              logosModuleCheck
              logosRustLint
              ;
            toolchain = toolchains."1.100.0";
          };

          # [stepSDK-plan §3.7, §4.4, §7.1 R6] Run §4.4 binary checks across every built Rust test
          # module (NEEDED, exact exports, zero STB_GNU_UNIQUE, glibc floor, versioned undefineds,
          # no STATIC_TLS/TEXTREL, RUNPATH /nix/store only, non-exec GNU_STACK).
          moduleCheck =
            version:
            let
              isLinux = pkgs.stdenv.hostPlatform.isLinux;
              ext = if isLinux then "map" else "exports";
              glibcFloor = if isLinux then pkgs.glibc.version else null;
              floorFlag = lib.optionalString (glibcFloor != null) "--glibc-floor ${glibcFloor}";
              g = ./tests/goldens/rendered;
            in
            pkgs.runCommand "logos-sdk-rust-module-check-${version}" {
              nativeBuildInputs = [
                logosModuleCheck
                pkgs.python3
              ] ++ lib.optional isLinux pkgs.binutils;
            } ''
              set -euo pipefail
              lib=${built.${version}}/lib
              {
                echo "== logos-module-check (rustc ${version}${lib.optionalString (glibcFloor != null) "; glibc floor ${glibcFloor}"})"
                for m in meter_module shapes_module tuner_module metrics_only_module idle_module coverage_module; do
                  logos-module-check "$lib/lib''${m}${dylib}" \
                    --exports "${g}/''${m}/''${m}.${ext}" \
                    --lang rust --placement direct ${floorFlag}
                done
                logos-module-check "$lib/libsensor_module${dylib}" \
                  --exports "${g}/sensor_module/sensor_module.${ext}" \
                  --async-api-symbol logos_sensor_module_MODULE_async_api \
                  --lang rust --placement direct ${floorFlag}
                logos-module-check "$lib/libconform_probe_module${dylib}" \
                  --exports "${g}/conform_probe_module/conform_probe_module.${ext}" \
                  --async-api-symbol logos_conform_probe_module_MODULE_async_api \
                  --lang rust --placement direct ${floorFlag}
                logos-module-check "$lib/libwatch_module${dylib}" \
                  --exports "${./tests/modules/watch-module/src/generated}/watch_module.${ext}" \
                  --lang rust --placement direct ${floorFlag}
              } 2>&1 | tee report.txt
              mkdir -p $out
              cp report.txt $out/
            '';

          rustLint = pkgs.runCommand "logos-sdk-rust-lint" {
            nativeBuildInputs = [ logosRustLint ];
          } ''
            set -euo pipefail
            {
              logos-rust-lint ${./template/src}
            } 2>&1 | tee report.txt
            mkdir -p $out
            cp report.txt $out/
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
            logosModuleCheck
            logosRustLint
            mkLogosRustModule
            ;
          checks = {
            inherit
              fmt
              clippy
              oracle
              differential
              goldensCurrent
              validators
              rustLint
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
            "conform-1.100.0" = conform "1.100.0";
            "conform-1.85.0" = conform "1.85.0";
            "module-check-1.100.0" = moduleCheck "1.100.0";
            "module-check-1.85.0" = moduleCheck "1.85.0";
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
        logos-module-check = bySystem.${system}.logosModuleCheck;
        logos-rust-lint = bySystem.${system}.logosRustLint;
        descriptions = bySystem.${system}.descriptions;
        desc-tools = bySystem.${system}.descTools;
        rendered = bySystem.${system}.rendered;
      });

      lib = {
        mkLogosRustModule =
          {
            system,
            ...
          }@args:
          bySystem.${system}.mkLogosRustModule (builtins.removeAttrs args [ "system" ]);
      };

      devShells = forAllSystems (system: {
        default = bySystem.${system}.pkgs.mkShell {
          packages = [ bySystem.${system}.lintToolchain ];
        };
      });

      formatter = forAllSystems (system: bySystem.${system}.pkgs.nixfmt-rfc-style);
    };
}
