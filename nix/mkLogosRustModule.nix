# Nix packaging helper `lib.mkLogosRustModule` (stepSDK-plan §3.7, §4.4, §7.1 R6).
#
# With a `target` (mobile plan M1.8) it builds the module for a phone instead (nix/mobile.nix): an
# Android triple gives a derivation, on x86_64 Linux; an iOS triple gives an app that builds the
# library with the host's Xcode when it runs, on a Mac.
{
  pkgs,
  toolchain,
  lcnConform,
  logosModuleCheck,
  logosRustLint,
  # nix/mobile.nix, for this host.
  mobile,
  glibcFloor ? null,
}:
{
  pname,
  version ? "0.1.0",
  src,
  moduleName,
  libName ? moduleName,
  exportsFile,
  descFile ? null,
  asyncApiSymbol ? null,
  placement ? "direct",
  sharedRuntime ? false,
  cargoLock ? null,
  cargoExtraArgs ? "",
  lintSrcDir ? null,
  allowLintFiles ? [ ],
  runConform ? (descFile != null),
  # A phone's Rust target triple (`mobile.targets`), or null for this host.
  target ? null,
}:
let
  inherit (pkgs) lib;
  dylib = pkgs.stdenv.hostPlatform.extensions.sharedLibrary;
  isLinux = pkgs.stdenv.hostPlatform.isLinux;
  linkZDefs = lib.optionalString isLinux "-C link-arg=-Wl,-z,defs";
  # Strip rustc's auto-generated `-Wl,--version-script=*/list` on Linux so transitive `#[no_mangle]`
  # symbols from C-FFI dependency crates (e.g. zerokit `rln` `ffi_*`) cannot bypass `exportsFile`.
  ccWrapper = pkgs.writeShellScriptBin "logos-rust-cc" ''
    args=()
    for a in "$@"; do
      case "$a" in
        -Wl,--version-script=*/list) continue ;;
      esac
      args+=("$a")
    done
    exec ${pkgs.stdenv.cc}/bin/cc "''${args[@]}"
  '';
  linkerFlag = lib.optionalString isLinux "-C linker=${ccWrapper}/bin/logos-rust-cc -C link-arg=-Wl,--version-script=${exportsFile}";
  # On macOS rustc passes its own export list as `-Wl,-exported_symbols_list` then `-Wl,<dir>/list`,
  # and ld64 exports the union of its lists, so rustc's would export a C-FFI dependency's
  # `#[no_mangle]` symbols beside `exportsFile`'s (which `logos-module-check`'s exact-export rule then
  # refuses). Drop rustc's, as on Linux above and for iOS (nix/mobile.nix): only `exportsFile` decides.
  # The wrapper matches that two-argument form alone. [IMPL]
  darwinCcWrapper = pkgs.writeShellScriptBin "logos-rust-cc" ''
    args=()
    while [ $# -gt 0 ]; do
      if [ "$1" = -Wl,-exported_symbols_list ] && [ $# -gt 1 ]; then
        case "$2" in
          -Wl,*/list)
            shift 2
            continue
            ;;
        esac
      fi
      args+=("$1")
      shift
    done
    exec ${pkgs.stdenv.cc}/bin/cc "''${args[@]}"
  '';
  darwinExportFlag = lib.optionalString (!isLinux) "-C linker=${darwinCcWrapper}/bin/logos-rust-cc -C link-arg=-Wl,-exported_symbols_list,${exportsFile}";
  asyncFlag = lib.optionalString (asyncApiSymbol != null) "--async-api-symbol ${asyncApiSymbol}";
  sharedFlag = lib.optionalString sharedRuntime "--shared-runtime";
  floorFlag = lib.optionalString (glibcFloor != null) "--glibc-floor ${glibcFloor}";
  allowFlags = lib.concatMapStringsSep " " (f: "--allow-file ${lib.escapeShellArg f}") allowLintFiles;

  modulePkg = pkgs.stdenv.mkDerivation {
    inherit pname version src;
    nativeBuildInputs = [
      toolchain
      pkgs.python3
    ] ++ (if isLinux then [ pkgs.binutils ] else [ pkgs.darwin.cctools ]);

    buildPhase = ''
      runHook preBuild
      export CARGO_HOME=$TMPDIR/cargo-home
      export CARGO_BUILD_JOBS=$NIX_BUILD_CORES
      export CARGO_TARGET_DIR=target
      export RUSTFLAGS="-D warnings ${linkZDefs} ${linkerFlag} ${darwinExportFlag}"
      cargo build --release --offline --locked ${cargoExtraArgs}
      runHook postBuild
    '';

    doCheck = true;
    checkPhase = ''
      runHook preCheck
      libfile="target/release/lib${libName}${dylib}"
      test -e "$libfile" || { echo "missing built library $libfile"; exit 1; }
      ${logosModuleCheck}/bin/logos-module-check "$libfile" \
        --exports ${exportsFile} \
        --lang rust \
        --placement ${placement} \
        ${asyncFlag} ${sharedFlag} ${floorFlag}
      ${lib.optionalString (lintSrcDir != null) ''
        ${logosRustLint}/bin/logos-rust-lint ${lintSrcDir} ${allowFlags}
      ''}
      runHook postCheck
    '';

    installPhase = ''
      runHook preInstall
      mkdir -p $out/lib
      cp "target/release/lib${libName}${dylib}" "$out/lib/"
      runHook postInstall
    '';

    passthru = {
      inherit moduleName libName placement;
      conformCheck = lib.optionalAttrs runConform (
        pkgs.runCommand "${pname}-conform" { } ''
          ${lcnConform}/bin/lcn-conform check \
            "${modulePkg}/lib/lib${libName}${dylib}" \
            --module:${moduleName} \
            --desc:${descFile} \
            | tee report.txt
          mkdir -p $out
          cp report.txt $out/
        ''
      );
    };
  };
in
if target == null then
  modulePkg
else
  # What `logos-module-check` and `lcn-conform` read is a desktop library: a phone's gets
  # `mobile-audit`, and nothing runs it on the host.
  assert lib.assertMsg (placement == "direct" && !sharedRuntime)
    "mkLogosRustModule: a phone has one process, the app's, and no Module Host, so placement is direct (G106, G900)";
  mobile.module {
    inherit
      pname
      version
      src
      libName
      exportsFile
      target
      asyncApiSymbol
      cargoExtraArgs
      lintSrcDir
      allowLintFiles
      ;
  }
