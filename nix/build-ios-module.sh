# The body of the app mkLogosRustModule gives for an iOS target (nix/mobile.nix sets src, target,
# envName, sdk, platform, minIos, linker, libName, exportsFile, auditArgs and cargoArgs, and defines
# lintSources). Needs Xcode, which Nix does not pin (D31, I47): the library is built when the app
# runs. It carries no signature of its own beyond what the linker adds: the app that embeds it signs
# it.
#
# Usage: <app> [DIR]   writes DIR/lib<libName>.dylib, DIR/build.log and DIR/audit.txt (default
# build/ios/<target>). A library that fails the lint, the build or the audit is not written.

mkdir -p "${1:-build/ios/$target}"
out=$(cd "${1:-build/ios/$target}" && pwd)
# What an earlier run left must not stand beside this run's log.
rm -f "$out/lib$libName.dylib" "$out/build.log" "$out/audit.txt"

# logos-rust-lint on the module's sources, when it gives lintSrcDir; it reads sources alone.
if ! lintSources; then
  echo "build-ios: logos-rust-lint refused the sources, so lib$libName.dylib is not built" >&2
  exit 1
fi

# A Nix shell's DEVELOPER_DIR, SDKROOT and deployment target name Nix's macOS SDK, where no iOS SDK
# is; and its `xcrun` may be xcbuild's. Xcode's, from any caller's environment.
unset DEVELOPER_DIR SDKROOT MACOSX_DEPLOYMENT_TARGET
if ! clang=$(/usr/bin/xcrun --sdk "$sdk" -f clang 2>/dev/null) ||
  ! sysroot=$(/usr/bin/xcrun --sdk "$sdk" --show-sdk-path 2>/dev/null); then
  echo "build-ios: no $sdk SDK; install Xcode and select it with xcode-select" >&2
  exit 1
fi

work=$(mktemp -d "${TMPDIR:-/tmp}/lcn-ios-rust-XXXXXX")
trap 'rm -rf "$work"' EXIT
cp -R "$src" "$work/src"
chmod -R u+w "$work/src"

export CARGO_HOME=$work/cargo-home CARGO_TARGET_DIR=$work/target
export "CARGO_TARGET_${envName}_LINKER=$linker" LOGOS_RUST_IOS_CLANG=$clang
# rustc takes the SDK and the deployment target from these, for the device and the simulator alike.
export SDKROOT=$sysroot IPHONEOS_DEPLOYMENT_TARGET=$minIos
# The module's own export list, and an install name under @rpath/ (G910's audit): whatever embeds the
# library finds it through its run paths. [IMPL]
export RUSTFLAGS="-D warnings --print=link-args \
  -C link-arg=-Wl,-exported_symbols_list,$exportsFile \
  -C link-arg=-Wl,-install_name,@rpath/lib$libName.dylib"
(cd "$work/src" && cargo build --release --offline --locked --target "$target" "${cargoArgs[@]}") \
  2>&1 | tee "$out/build.log"

# Audited where it was built; only a library that passes reaches DIR. The audit's faults go to
# standard error, so both streams go to audit.txt.
lib=$work/target/$target/release/lib$libName.dylib
if ! mobile-audit --platform "$platform" "${auditArgs[@]}" --exports "$exportsFile" "$lib" 2>&1 |
  sed "s|^$lib:|$out/lib$libName.dylib:|" | tee "$out/audit.txt"; then
  echo "build-ios: the audit refused lib$libName.dylib, so it is not written to $out" >&2
  exit 1
fi
install -m755 "$lib" "$out/"
