# Logos Rust Module Kit (`MODULE-KIT`) Guide

This guide explains how to author, build, test, and package Logos modules using `logos-sdk-rust`
(stepSDK-plan §3, §6, §7.1 R6).

## 1. Toolchain & Dependencies

- **Pinned toolchain:** Rust `1.100.0` (edition 2024), with an **MSRV of `1.85.0`**.
- **Dependencies:** `logos-sdk` depends on **`std` only** — no `serde`, no `libc`, no proc-macro
  crates, no async runtime crates.
- **No author `unsafe`:** Every `extern "C"` entry point, callback trampoline, and C-ABI conversion
  lives in `logos-sdk` or in renderer-generated code under `generated/`. Author code sets
  `#![deny(unsafe_code)]` at the crate root and `#[allow(unsafe_code)]` only on `mod generated;`,
  enforced by `logos-rust-lint`.

## 2. Generating Bindings

1. Describe your CDDL contract with `lcn-common describe` (from `logos-sdk-common`):
   ```sh
   lcn-common describe --out:generated --module:my_module contracts/my_module.cddl
   ```
2. Render Rust bindings with `logos-sdk-gen`:
   ```sh
   logos-sdk-gen render --out src/generated generated/my_module.lcnbd
   # Add --async-api for confined / deferred providers exporting `_MODULE_async_api`:
   logos-sdk-gen render --async-api --out src/generated generated/my_module.lcnbd
   ```
   This writes:
   - `<stem>_types.rs`: typed structs/enums, deterministic CBOR codec, schema validators, `Event`
     impls, and `repr(C)` mirrors.
   - `<stem>_provider.rs`: both `Provider` (shared mode) and `ConfinedProvider` (confined mode).
   - `<stem>_client.rs`: typed consumer `Client` (`call`, `<method>_async`, `prepare_<method>`,
     `subscribe_<event>`).
   - `<stem>_module.rs`, `<stem>.exports`, `<stem>.map`: exported C ABI symbols and export lists.

Commit generated files and check freshness in CI with `logos-sdk-gen render --check`.

## 3. Shared Mode vs. Confined Mode

### Shared Mode (`SharedHooks<Runtime<MyModule>>`)
- Your module type must be `Send + Sync + 'static`; handlers take `&self` and run directly on the
  calling thread (INTERFACE §2.8).
- **Re-entrancy rule (INTERFACE l.1924):** Direct event subscribers may re-enter your module on the
  publishing thread. **Never call `services.publish(...)` while holding your own plain `Mutex`.**
- The per-instance **service thread** starts lazily on first need (handed-off prepared-call
  releases, deferred failure reports). A provider that never needs it spawns zero SDK threads.

### Confined Mode (`ConfinedHooks<ConfinedRuntime<MyModule>>`)
- Export `_MODULE_async_api` (`logos-sdk-gen render --async-api`).
- Each instance owns one module thread running the SDK's single-thread `std::task::Wake` executor.
  Your module type may be `!Send` (e.g. `Cell`, `RefCell`, `Rc`) — it is created, invoked,
  destroyed, and dropped exclusively on its module thread.
- Use `services.poster()` (`Send + Clone`) to post closures back from external threads. Posts after
  destroy are refused and dropped on the posting thread (G440).
- **G337 Publish Departure (Appendix A.4):** `services.publish(&ev)` enqueues into a dedicated
  publisher thread bounded at **64 events or 1 MiB**, returning `Ok(())` on enqueue or
  `Err(NOT_READY)` when full — it reports enqueue status, not the Runtime callback's answer. Use
  `services.publish_async(&ev).await` when you need the Runtime's delivery status.
- **Re-entry on the module thread (G337):** A direct subscriber of `inv.publish_scoped(...)` may call
  your module back on its module thread. The call runs inline, and other tasks may run while it
  waits: never hold a `RefCell` borrow across `publish_scoped`.
- **No blocking calls on the module thread:** Synchronous `Route::call_*` and `RouteSet::call_rc_*`
  are refused with `NOT_READY` on a confined module thread to prevent deadlocks; use async
  `<method>_async(...).await` or `prepare_*`.

## 4. Blocking Lanes

Long-running or CPU-bound work (proofs, Argon2id, blocking C FFI) runs on named **lanes** created
via `services.add_lane(LaneConfig { ... })?`. It starts all of the lane's workers, and fails with
`MODULE_ERROR` when one does not start, so that `init` fails rather than a later call. Configure it as
follows:
- Configure `workers`, `queue_bound`, `on_full` (`FullQueuePolicy::Wait` or `Refuse`), and
  `on_destroy` (`DestroyPolicy::Join` by default, or `Detach` only as a declared exception for
  libraries that cannot stop and run in their own process). `destroy` waits for the call into the Runtime
  that a detached job is in, refuses every later one with `NOT_READY`, and ends its wait for a prepared
  call's outcome with `CANCELLED`. If the call was not submitted yet, an `AsyncCall` ends with `NOT_READY`, and
  a `PreparedCall`'s handler is dropped unrun. Let the job make no synchronous `call_*` that may take long:
  nothing can cancel that, so `destroy` waits for the provider.
- On a `Wait` lane, backpressure blocks the submitting thread (which on a direct route is the
  consumer's thread).
- Blocking handlers **should periodically check `inv.is_cancelled()`** so Runtime drains finish
  without hitting forced teardown.
- Queued jobs cancelled before a worker picks them up are removed and answered `CANCELLED`.

## 5. Unified 5-Step Destroy Order (Fable S6)

Before `_MODULE_destroy` returns, confined mode executes:
1. Request teardown cancellation on every outstanding async invocation (G338).
2. Run the author's `destroy(&self)` on the module thread, where posted completions and publication
   replies still run — stop your underlying library here.
3. Close all lanes (queued jobs answered `NOT_READY`, running jobs joined or detached), then wait
   up to 2 s for remaining outstanding invocations and complete survivors `NOT_READY`.
4. Drain queued events and join the publisher thread, close the post gate and drop the remaining
   suspended tasks.
5. Drop the module value (`Drop`) on the module thread, as the last of your code to run. Then join the
   module thread and the service thread, end the uses of the Runtime's bindings (IF l.1956-1962), close
   every `RouteSet` that is still open, whose handlers are waited for, and release the SDK's remaining
   prepared calls. The raw pointer of `services.runtime_control()` is not counted as a use: it is null from
   here on, and `destroy` does not wait for what you do with it.

**Limit:** G609 puts the releases and the SDK's threads before the module's drop. Here they come after it,
because what your `Drop` gives back is handed to the service thread. So a completion handler of a prepared
call that you still hold may run during your `Drop` and after it. It owns what it captures; let it touch
nothing that `Drop` takes down, or drop the call in `destroy`.

Shared mode has no module thread, lanes or deferred invocations of its own, and its
`destroy(self)` takes the module, so steps 2 and 5 are one: the author's `destroy` and `Drop` run
first, while handed-off releases still run, then the rest of step 5 follows. Stop your own threads in
`destroy`. One that goes on is treated as a detached job is.

## 6. Panic Policy & Process Placement (Q4(a))

Every ABI entry, trampoline, lane worker, executor task, publisher, and service thread runs under
`catch_unwind`:
- On the first caught panic in a ready instance: the failing call answers `MODULE_ERROR`, the
  instance enters the failed state (every subsequent call answers `MODULE_ERROR`, a confined
  instance's calls in flight are answered `MODULE_ERROR` and their tasks dropped, queued lane jobs
  drain as `MODULE_ERROR`, running lane job results are replaced with `MODULE_ERROR`, and no posted
  closure, event, end or completion handler of yours starts any more; a task that awaits a consumer's
  call wakes with `MODULE_ERROR`), and the SDK submits one prepared `report_failure` call to Runtime
  Control carrying fixed text `"panic in \`<method>\`"` — never the panic payload.
- A panic in a callback that answers no call (a posted closure, an event, end or completion
  handler, an invocation's cancel hook, the waker of an executor of yours that the SDK wakes) fails the
  instance the same way. The report names the kind of callback.
- **Panic messages are not printed.** A panic's message can hold anything the code formatted into
  it, a marked payload included, so for a panic in guarded code (everything the SDK calls, and its own
  threads) the SDK's panic hook writes the location and a fixed text to standard error, with a
  backtrace under `RUST_BACKTRACE`. Any other panic goes to the hook that was there before. This holds
  for every module, marked or not. Two things are yours:
  - **Your own threads are not covered** (`std::thread::spawn`, tokio's workers) unless you mark them:
    call `logos_sdk::panic::guard_thread()` first on each, or
    `runtime_builder.on_thread_start(logos_sdk::panic::guard_thread)`. It catches nothing.
  - **A hook installed after the SDK's** (by your library, or by you) sees every panic with its
    payload. Call `logos_sdk::panic::reinstall_panic_hook(scope)` right after it is installed. Calling
    it again is harmless. Until that call, the other hook prints guarded panics too.
    - `HookScope::Guarded` keeps the other hook for unguarded panics. During the call, a panic on
      another thread can reach Rust's default hook, since the standard library cannot wrap a hook at
      once.
    - `HookScope::WholeLibrary` is for a library that starts threads you cannot mark, and for an abort
      profile: from then on no panic raised in your `cdylib` prints a message, guarded or not. The
      other hook is dropped. The scope holds for the process's life, but a hook installed later still
      needs another call.

  A library that installs its hook on a thread of its own must have done so before the call. A module
  that starts its library from `init` and waits for the answer calls it after the wait:

  ```rust
  std::thread::spawn(move || {
      library.start(config); // installs its own panic hook
      let _ = tx.send(());
  });
  let started = rx.recv_timeout(START_TIMEOUT);
  reinstall_panic_hook(HookScope::WholeLibrary); // after the wait, and before its `?`
  started.map_err(|_| Failure::module("the library did not start"))?;
  ```
- Marked fields use `Sensitive<T>`, which prints no value in `Debug`/`Display` and wipes on drop.
- **Abort profiles:** A module built with `panic = "unwind"` reports an unrecoverable failure itself
  (RUNTIME l.3654). One built with `panic = "abort"` ends its process at the first panic, and the
  Runtime detects that the realization failed (RUNTIME l.3657). Both conform. What an abort costs:
  - no call is answered `MODULE_ERROR`, and no `report_failure` is made;
  - neither your `destroy` nor any of the SDK's teardown runs;
  - the wipes owed on a failure path (INTERFACE l.361-362) do not run, so a host that holds secrets
    should have core dumps off.

  Only the panic hook runs, so call `reinstall_panic_hook(HookScope::WholeLibrary)` as above. Place such
  a module in its own process (`hosted_dynamic` / `placement = "process"`), never in `direct_dynamic`.

## 7. Consumers (`RouteSet` & Typed Clients)

- Create a `RouteSet` from `init.services` (`RouteSet::new` / `RouteSet::new_confined`).
- Open routes with `set.open_route(contract_root, schema_cbor, cardinality, on_route_end)` and
  wrap each `Route` in the generated `<stem>_client::Client::new(route)`.
- Operations on one `Route` are serialized (IF §2.8), clones of it included: one waits for another
  thread's, and a synchronous call holds the route until it returns. Use one `Route` per thread for
  calls that should run at once. `release()` waits for the operation in progress and refuses the others.
- **Limit:** a route that a lane's synchronous call uses is held for the call's whole duration, so the
  module thread stops at its next operation on it, an async call's preparation or an unsubscription
  included, and everything else on that thread with it. Give the lane a route of its own.
- A route's event handlers and end handlers may not operate on that route (`NOT_READY`), except that an
  event handler may unsubscribe its own subscription. To end another one, do it after the handler
  returned (IF l.1937).
- **Do not close a `RouteSet`, or drop the last reference to it, inside an event, end or completion handler of
  one of its routes or calls** (IF l.1485, l.2043). Call its `close()` in your `destroy`, and give a handler a
  `Weak` of it. What the SDK does:
  - `Route::release()` in an event or end handler is deferred: the set's service thread runs it, or a confined
    module's module thread. Dropping a `Route` releases nothing, because its set keeps the route until
    `close()`.
  - `RouteSet::close()`, which a set's drop runs, is neither refused nor deferred in an event handler or a
    subscription's end handler. It releases the routes at once, and does not wait for the handler it runs in. A
    later `close()` from outside waits for that handler. The one inside may wait forever when a release of the
    handler's route is already under way, a deferred one included.
  - In a route's end handler, which runs inside the Runtime's callback, it is undefined: the Runtime's release
    waits for active callbacks, and may wait for this one forever.
  - In a completion handler of one of the set's own calls it is refused: one line on standard error says so,
    nothing has changed, and a later `close()` from outside does it all [IMPL]. When the last reference is dropped
    there, one line says so, and the set stays open until `destroy` closes it.
  - The same holds inside an operation on one of the set's own routes, on that operation's thread (IF l.1935)
    [IMPL]: in a synchronous call that re-entered your module, or when a route's release or a refused
    subscription drops the handler that holds the last reference.
  - Inside an operation on the Runtime Control binding (`call_rc_*`, `open_route`, a preparation there) a first
    close goes on and does it all.
- **Every `close()` waits** for the set's handlers and completions, and a later one for the first one's end. So
  call none while you hold a lock that a handler or a completion takes, nor inside a provider handler that a
  synchronous call on one of the set's routes waits for. A later `close()` inside a handler, a completion or an
  operation that re-entered your module, or on the first one's own thread, returns at once, because the first
  may wait for it.
- **`destroy` closes every set that is still open**, and waits for the handlers that closed or dropped theirs. Do
  not count on it: its handlers then run after your `destroy` and your `Drop`.
- A set that is closed and dropped only inside its own handlers stays with the instance until `destroy`: a small
  record and one ended thread for each such set.
- A close ends the set's preparations too: it waits for those on other threads, and a call prepared meanwhile is
  released unsubmitted and refused with `NOT_READY`.
- Every subscription enforces G339's **1024-event** delivery bound: exceeding 1024 waiting events
  drains queued events and ends the subscription with `MODULE_ERROR`.
- A successful unsubscription discards the events that are still queued (IF l.1408): no handler of that
  subscription begins after it, a handler's own unsubscription included. After a failed one nothing has
  changed: events go on reaching the handler, and the next `unsubscribe` asks the Runtime again [IMPL]. While
  one waits for the Runtime's answer, another of the same subscription is refused with `NOT_READY`.
- A typed subscription also ends with `MODULE_ERROR` at an event that does not decode (IF l.1472). Here the
  queued events are dropped, because the lost one comes before them, and one line on standard error names the
  event. The cause is a fault that repeats, so subscribing again at once may loop. A raw subscription gets the
  bytes as they are.
- Keep a submitted `PreparedCall` until its completion ran, or until `destroy`. Dropping it releases it, and
  that cancels a call that has no outcome yet (IF l.2041): a call that is submitted and dropped at once may
  never reach its provider. An `AsyncCall<T>` is cancelled the same way when its future is dropped.
- **When `release()` or the drop of a `PreparedCall` returns, its completion handler has returned** (IF l.2041,
  l.2045), also when a `close()` or another thread's `release()` came first. The same holds for the drop of an
  `AsyncCall<T>`. So do neither while you hold a lock that the handler takes. The exceptions:
  - In the call's own completion handler the release is handed off.
  - In some places it does not wait for a release on another thread, because that one may be waiting for it
    [IMPL]: in another call's completion handler, in a route's event or end handler, and in an operation that
    re-entered your module. The last one is a method or handler of your module that runs nested in your module's
    own synchronous call, on the same thread. Its author cannot see that it does.
  - Nor does it where a release drops a handler that held the call: the destructor of what the handler captured
    runs inside that release.
- The handler of a call that was never submitted does not run (IF l.2040). The call's release drops it, and with
  it what it captured, on the thread that releases the call: yours, or the one that closes the set. The handler
  of a preparation that failed is dropped on your thread, after the operation. No `close()` and no `destroy`
  waits for such a drop on another thread.
- An `AsyncCall<T>` is prepared and submitted in one go. When a close or `destroy` comes between the two, it ends
  with `NOT_READY` [IMPL], like one that begins later: the call reached no provider.
- `PreparedCall` and `AsyncCall<T>` handle all four INTERFACE §2.9.1 release cases automatically
  (including dropping inside a completion callback via hand-off, wiping unconsumed marked results,
  and sweeping forgotten calls on `RouteSet::close()`).

## 8. Packaging & Checks

Use `logos-sdk-rust.lib.mkLogosRustModule` in your module flake:
- Links Linux `cdylib`s with `-Wl,-z,defs`.
- Lets your export list alone decide what the library exports: pass the `.map` list on Linux and the
  `.exports` list on macOS. rustc's own list, which would also export a dependency's `#[no_mangle]`
  functions (a C-FFI crate's entry points), is left out of the link on both, so the exact-export rule
  below holds with such a dependency. The check `meter-module-host-planted` builds `meter_module` with
  one planted in the SDK crate.
- Runs `logos-module-check` (§4.4: no `libstdc++.so.6` unless `--shared-runtime --placement process`,
  exact exports, zero `STB_GNU_UNIQUE`, glibc floor, versioned undefineds, no `STATIC_TLS`/
  `TEXTREL`, `/nix/store` `RUNPATH`, non-executable `GNU_STACK`).
- Runs `logos-rust-lint` on author sources and `lcn-conform check` on the built artifact.

### Phones (Android and iOS)

Give `mkLogosRustModule` a `target`, one Rust triple, to build the module for a phone instead. A phone runs
one process, the app's, so `placement` stays `direct`. Each library gets logos-sdk-common's `mobile-audit`
(DECISIONS G910) in place of `logos-module-check`: its exports are its list's alone, it needs only the
platform's libraries, and it calls nothing that maps a library or starts a program (`dlopen`, `dlsym`,
`fork`, `exec*`, `posix_spawn*`, `system`, `popen`, ...). Rust's `std` itself references some of these
(`std::process` among them), so a module that uses those parts of `std` is refused, and the audit names
the symbol. `lcn-conform` does not run: nothing loads the library on the host. `logos-rust-lint` still
reads your sources. Phone libraries are built with Rust 1.100.0 alone; the MSRV is not shown for them.

- **Android**, `x86_64-linux-android` and `aarch64-linux-android`, for API 33 and later: a derivation, built
  on x86_64 Linux with logos-sdk-common's NDK, `android-ndk`. Pass the `.map` export list. The
  library is `lib/lib<name>.so`, beside `build.log` (the link line) and `audit.txt`. It is linked with
  `-z defs`, your list as its version script, its file name as its SONAME and 16 KiB pages, which
  Android 15 devices with 16 KiB pages need.
- **iOS**, `aarch64-apple-ios` (devices) and `aarch64-apple-ios-sim` (the simulator on Apple silicon), for
  iOS 15.0 and later: an app, run on a Mac with Xcode, since Nix does not pin Xcode. It uses the Xcode
  `xcode-select` names, whatever the caller's `DEVELOPER_DIR` and `SDKROOT` say, so it works from a Nix
  shell too. Pass the `.exports` list. `nix run <your flake>#<app> [DIR]` writes `DIR/lib<name>.dylib`,
  `build.log` and `audit.txt`. With `lintSrcDir`, your sources are linted before the build; a library
  that fails the audit is not written (`audit.txt` says why). The library is a plain dylib whose install
  name is `@rpath/lib<name>.dylib`. An app ships a module as an embedded framework (install name
  `@rpath/<name>.framework/<name>`), signed by the app: that shape comes with the mobile plan's M2.4.

On both, only your list decides what the library exports: rustc's own list, which would also export a
dependency's `#[no_mangle]` functions, is left out of the link. So an async module renders its lists with
`--async-api`, which puts its `_MODULE_async_api` symbol in them, and passes `asyncApiSymbol`: the audit
then requires the library to export it.

```nix
packages.x86_64-linux.my-module-android-arm64 = logos-sdk-rust.lib.mkLogosRustModule {
  system = "x86_64-linux";
  pname = "my-module";
  src = ./.;
  moduleName = "my_module";
  exportsFile = ./src/generated/my_module.map;
  target = "aarch64-linux-android";
};
apps.aarch64-darwin.build-ios-sim = {
  type = "app";
  program = nixpkgs.lib.getExe (logos-sdk-rust.lib.mkLogosRustModule {
    system = "aarch64-darwin";
    pname = "my-module";
    src = ./.;
    moduleName = "my_module";
    exportsFile = ./src/generated/my_module.exports;
    target = "aarch64-apple-ios-sim";
  });
};
```

This repository builds its test module `meter_module` that way: `meter-module-android-x86_64` and
`meter-module-android-arm64` are packages and checks on x86_64 Linux, and `nix run .#build-ios-meter-module
[DIR]` builds the two iOS libraries on a Mac. Beside them, a build with a `#[no_mangle]` function planted
in the SDK crate must still export `meter_module`'s list alone: the check `meter-module-android-x86_64-planted`,
and the app's last step, which builds into a temporary directory, so `DIR` holds the real libraries alone.
