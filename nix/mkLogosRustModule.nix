# Nix packaging helper `lib.mkLogosRustModule` (stepSDK-plan §3.7, §4.4, §7.1 R6).
{
  pkgs,
  toolchain,
  lcnConform,
  logosModuleCheck,
  logosRustLint,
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
  darwinExportFlag = lib.optionalString (!isLinux) "-C link-arg=-Wl,-exported_symbols_list,${exportsFile}";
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
modulePkg
