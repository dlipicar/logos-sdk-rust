#!/usr/bin/env python3
"""Real-engine hosted & panic-policy acceptance suite (stepSDK-plan §6.4, §7.1 R4/R5, §7.2 C7).

Runs real `logosd` + `logosctl` + `logos-module-host` processes against built module shared
libraries (Rust, Nim, and/or C++) to verify:
  1. Direct (`direct_dynamic`) and process-hosted (`hosted_dynamic`) provider lifecycle,
     describe, sync/async calls, declared errors, and clean stop.
  2. Panic policy against the real `logos-core-nim` engine (Fable R8):
     - `direct_dynamic` panic (`restart: disabled`): call answers MODULE_ERROR without leaking
       panic payload, `report_failure` moves instance to `error`, `logosd` and peer modules survive.
     - `direct_dynamic` panic (`restart: backoff`): engine restarts instance back to `ready` and
       a fresh call succeeds.
     - `hosted_dynamic` panic (`restart: disabled` and `backoff`): same engine transition & restart.
     - `hosted_dynamic` `panic = "abort"` module: aborting module ends ONLY its own Module Host
       process; `logosd` and peer modules survive cleanly.
  3. Cross-language routes under `logosd` (`direct_dynamic` and `hosted_dynamic`):
     - `watch_module` -> `meter_module` (route open, sync call, async prepared call, event
       subscription + delivery, route renew, route close) across Rust<->Rust, Rust<->Nim,
       Nim<->Rust, and (when provided for C7) C++<->Rust and C++<->Nim.
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path


def run(cmd: list[str], *, check: bool = False, timeout: int = 120) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        cmd,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        check=check,
        timeout=timeout,
    )


def blake3_hex(desc_tools: str, path: str) -> str:
    r = run([desc_tools, "blake3", path], check=True)
    h = r.stdout.strip()
    assert len(h) == 64, f"unexpected blake3 hex for {path}: {h!r}"
    return h


def contract_info(desc_tools: str, path: str) -> tuple[str | None, list[str]]:
    r = run([desc_tools, "contracts", path], check=True)
    primary: str | None = None
    impls: list[str] = []
    for line in r.stdout.splitlines():
        parts = line.strip().split(" ", 1)
        if len(parts) != 2:
            continue
        kind, h = parts[0], parts[1].strip()
        assert len(h) == 64, f"unexpected schema root hex for {path}: {h!r}"
        if kind == "primary":
            primary = h
        elif kind == "implements":
            impls.append(h)
    assert primary is not None or impls, f"no contracts found in {path}: {r.stdout}"
    return primary, impls


def schema_response_hex(desc_tools: str, lcnbd: str) -> str:
    r = run([desc_tools, "schema", lcnbd], check=True)
    h = r.stdout.strip()
    assert len(h) > 0 and len(h) % 2 == 0, f"unexpected schema hex for {lcnbd}: {h!r}"
    return h


def cbor_diag(val) -> str:
    """Serialize a Python structure to CBOR diagnostic notation (supports raw h'...' bytes)."""
    if isinstance(val, RawDiag):
        return val.text
    if isinstance(val, bool):
        return "true" if val else "false"
    if isinstance(val, int):
        return str(val)
    if isinstance(val, str):
        return json.dumps(val)
    if isinstance(val, list):
        return "[" + ", ".join(cbor_diag(v) for v in val) + "]"
    if isinstance(val, dict):
        items = ", ".join(f"{json.dumps(k)}: {cbor_diag(v)}" for k, v in val.items())
        return "{" + items + "}"
    raise TypeError(f"unsupported diag value: {type(val)}")


class RawDiag:
    def __init__(self, text: str) -> None:
        self.text = text


def hbytes(hex_str: str) -> RawDiag:
    return RawDiag(f"h'{hex_str}'")


def schema_commitment(root_hex: str) -> dict:
    return {
        "commitment_model": "logos.commitment-model.2026-10",
        "hash_profile": "logos.hash-profile.2026-08.choice-index",
        "hash_suite": "logos.hash-suite.blake3-256",
        "schema_root": hbytes(root_hex),
    }


def app_module(
    instance: str,
    module: str,
    lib_path: str,
    lib_hash: str,
    contracts: tuple[str | None, list[str]],
    *,
    hosted: bool,
    state_assignment: str | None = None,
    requires: list[str] | None = None,
) -> dict:
    primary, impls = contracts
    artifact = {
        "id": instance,
        "local_path": os.path.realpath(lib_path),
        "hash": hbytes(lib_hash),
        "hash_suite": "logos.hash-suite.blake3-256",
    }
    impl = (
        {"strategy": "hosted_dynamic", "placement": "process", "artifact": artifact}
        if hosted
        else {"strategy": "direct_dynamic", "artifact": artifact}
    )
    m: dict = {
        "instance": instance,
        "module": module,
        "implementation": impl,
    }
    if primary is not None:
        m["primary_contract"] = schema_commitment(primary)
    if impls:
        m["implements"] = [schema_commitment(r) for r in impls]
    if requires:
        m["requires"] = [{"contract": schema_commitment(r), "cardinality": "single"} for r in requires]
    if state_assignment is not None:
        m["state_assignment"] = state_assignment
    return m


def allow_rc(subject_instance: str, methods: list[str]) -> dict:
    return {
        "kind": "allow",
        "subject": {"instances": [subject_instance]},
        "scopes": [
            {
                "kind": "runtime-control",
                "methods": sorted(methods),
            }
        ],
    }


def allow_all_provider(subject_instance: str, schema_root: str, actions: list[str]) -> dict:
    return {
        "kind": "allow",
        "subject": {"instances": [subject_instance]},
        "scopes": [
            {
                "kind": "provider-access",
                "contract": schema_commitment(schema_root),
                "actions": sorted(actions),
            }
        ],
    }


def allow_cli_provider(schema_root: str) -> dict:
    return allow_all_provider(
        "lcn_call",
        schema_root,
        ["call", "discover", "establish-route", "renew-route", "subscribe-event"],
    )


def allow_publish(provider_instance: str, schema_root: str) -> dict:
    return allow_all_provider(provider_instance, schema_root, ["publish-event"])


class DaemonSession:
    """Manages one short-path `logosd` session directory + process."""

    _seq = 0

    def __init__(self, logosd_dir: str, logosctl: str, keep_on_fail: bool = False) -> None:
        DaemonSession._seq += 1
        self.logosd_dir = logosd_dir
        self.logosd_bin = os.path.join(logosd_dir, "bin", "logosd")
        self.logosctl = logosctl
        self.keep_on_fail = keep_on_fail
        # Keep session path short for Unix sun_path limit (<= 75 bytes on macOS, <= 79 on Linux).
        base_tmp = os.environ.get("TMPDIR", "/tmp")
        if len(base_tmp) > 20 or not os.path.isdir(base_tmp):
            base_tmp = "/tmp"
        self.root = tempfile.mkdtemp(prefix=f"lh{os.getpid()}_{DaemonSession._seq}_", dir=base_tmp)
        self.session = os.path.join(self.root, "s")
        self.host_copy = os.path.join(self.root, "h")
        os.makedirs(self.host_copy, mode=0o755)
        self.host_bin = os.path.join(self.host_copy, "logos-module-host")
        shutil.copy2(os.path.join(logosd_dir, "libexec", "logos-core", "logos-module-host"), self.host_bin)
        os.chmod(self.host_bin, 0o755)
        self.proc: subprocess.Popen[str] | None = None
        self.log_path = os.path.join(self.root, "logosd.err")
        self._log_file = None

    def ctl(self, *args: str, json_out: bool = False, timeout: int = 120) -> subprocess.CompletedProcess[str]:
        cmd = [self.logosctl, "--session-dir", self.session]
        if json_out:
            cmd.append("--json")
        cmd.extend(args)
        return run(cmd, timeout=timeout)

    def ctl_json(self, *args: str, timeout: int = 120) -> tuple[int, dict]:
        r = self.ctl(*args, json_out=True, timeout=timeout)
        try:
            return r.returncode, json.loads(r.stdout)
        except Exception:
            return r.returncode, {"_raw_stdout": r.stdout, "_raw_stderr": r.stderr}

    def init(
        self,
        *,
        modules: list[dict],
        policy_rules: list[dict],
        orchestration: dict | None = None,
        pre_files: dict[str, str] | None = None,
    ) -> None:
        policy_file = os.path.join(self.root, "policy.diag")
        Path(policy_file).write_text(cbor_diag(policy_rules))
        r = self.ctl("init", "--policy", f"@{policy_file}")
        if r.returncode != 0:
            raise RuntimeError(f"logosctl init failed ({r.returncode}): {r.stdout}\n{r.stderr}")

        cfg_orig = os.path.join(self.root, "orig.diag")
        r = self.ctl("daemon", "config", "get", "--format", "diag", "--out", cfg_orig)
        if r.returncode != 0:
            raise RuntimeError(f"daemon config get failed: {r.stdout}\n{r.stderr}")
        orig_text = Path(cfg_orig).read_text().strip()
        assert orig_text.startswith("{") and orig_text.endswith("}"), orig_text

        # Inject runtime.module_host, modules, and optional orchestration into CBOR diagnostic config.
        patched = orig_text.replace(
            '"runtime": {',
            f'"runtime": {{"module_host": {json.dumps(self.host_bin)}, ',
            1,
        )
        assert self.host_bin in patched, f"failed to inject module_host into: {orig_text}"
        extra = f', "modules": {cbor_diag(modules)}'
        if orchestration is not None:
            extra += f', "orchestration": {cbor_diag(orchestration)}'
        patched = patched[:-1] + extra + "}"

        cfg_new = os.path.join(self.root, "new.diag")
        Path(cfg_new).write_text(patched)
        r = self.ctl("daemon", "config", "set", f"@{cfg_new}")
        if r.returncode != 0:
            raise RuntimeError(
                f"daemon config set failed ({r.returncode}): {r.stdout}\n{r.stderr}\nCONFIG:\n{patched}"
            )

        if pre_files:
            for rel, content in pre_files.items():
                dst = os.path.join(self.session, rel)
                os.makedirs(os.path.dirname(dst), exist_ok=True)
                Path(dst).write_text(content)

    def start(self) -> None:
        self._log_file = open(self.log_path, "w")
        self.proc = subprocess.Popen(
            [self.logosd_bin, "--session-dir", self.session],
            stdout=subprocess.DEVNULL,
            stderr=self._log_file,
            text=True,
        )
        deadline = time.monotonic() + 60.0
        while time.monotonic() < deadline:
            if self.proc.poll() is not None:
                raise RuntimeError(f"logosd exited early ({self.proc.returncode}):\n{self.stderr_text()}")
            r = self.ctl("status", timeout=10)
            if r.returncode == 0:
                return
            time.sleep(0.05)
        raise RuntimeError(f"logosd did not become ready:\n{self.stderr_text()}")

    def stderr_text(self) -> str:
        if self._log_file is not None:
            self._log_file.flush()
        return Path(self.log_path).read_text() if os.path.exists(self.log_path) else ""

    def instance_state(self, instance: str) -> str:
        code, data = self.ctl_json("module", "ls")
        if code != 0:
            return ""
        for m in data.get("result", {}).get("modules", []):
            if m.get("instance") == instance:
                return m.get("state", "")
        return ""

    def wait_state(self, instance: str, want: set[str], timeout: float = 30.0) -> str:
        deadline = time.monotonic() + timeout
        last = ""
        while time.monotonic() < deadline:
            last = self.instance_state(instance)
            if last in want:
                return last
            time.sleep(0.05)
        raise AssertionError(
            f"instance {instance!r} stayed in {last!r}, expected one of {sorted(want)}\n"
            f"logosd stderr:\n{self.stderr_text()}"
        )

    def stop(self, expect_ok: bool = True) -> None:
        if self.proc is not None and self.proc.poll() is None:
            r = self.ctl("daemon", "stop", "--wait", timeout=60)
            try:
                rc = self.proc.wait(timeout=30)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait()
                raise RuntimeError(f"logosd hung on stop:\n{self.stderr_text()}")
            if expect_ok and (r.returncode != 0 or rc != 0):
                raise RuntimeError(
                    f"logosd stop failed (ctl={r.returncode}, daemon={rc}):\n"
                    f"ctl stderr: {r.stderr}\nlogosd stderr:\n{self.stderr_text()}"
                )
        if self._log_file is not None:
            self._log_file.close()
            self._log_file = None

    def cleanup(self, failed: bool = False) -> None:
        try:
            self.stop(expect_ok=False)
        except Exception:
            pass
        if not (failed and self.keep_on_fail):
            shutil.rmtree(self.root, ignore_errors=True)


def run_case(name: str, fn) -> None:
    print(f"== {name}", flush=True)
    t0 = time.monotonic()
    fn()
    dt = time.monotonic() - t0
    print(f"ok   {name} ({dt:.2f}s)", flush=True)


def main() -> int:
    ap = argparse.ArgumentParser(description="logosd real-engine hosted & panic-policy acceptance")
    ap.add_argument("--logosd", required=True, help="Path to packaged logosd output dir")
    ap.add_argument("--logosctl", required=True, help="Path to logosctl binary")
    ap.add_argument("--desc-tools", required=True, help="Path to desc_tools binary")
    ap.add_argument("--rust-lib-dir", required=True, help="Dir containing Rust test module shared libs")
    ap.add_argument("--rust-abort-probe", help="Path to panic=abort libconform_probe_module shared lib")
    ap.add_argument("--nim-meter", help="Path to Nim libmeter_module shared lib")
    ap.add_argument("--nim-watch", help="Path to Nim libwatch_module shared lib")
    ap.add_argument("--cpp-meter", help="Path to C++ libmeter_module shared lib (C7)")
    ap.add_argument("--cpp-watch", help="Path to C++ libwatch_module shared lib (C7)")
    ap.add_argument("--cpp-sensor", help="Path to C++ libsensor_module shared lib (C7)")
    ap.add_argument("--cpp-probe", help="Path to C++ libconform_probe_module shared lib (C7)")
    ap.add_argument("--meter-cddl", required=True)
    ap.add_argument("--sensor-cddl", required=True)
    ap.add_argument("--probe-cddl", required=True)
    ap.add_argument("--watch-cddl", required=True)
    ap.add_argument("--meter-lcnbd", required=True)
    ap.add_argument("--dylib-ext", default=".so")
    ap.add_argument("--keep-on-fail", action="store_true")
    args = ap.parse_args()

    ext = args.dylib_ext
    dt = args.desc_tools

    contracts = {
        "meter": contract_info(dt, args.meter_cddl),
        "sensor": contract_info(dt, args.sensor_cddl),
        "probe": contract_info(dt, args.probe_cddl),
        "watch": contract_info(dt, args.watch_cddl),
    }
    meter_root = contracts["meter"][0]
    assert meter_root is not None
    sensor_primary = contracts["sensor"][0]
    assert sensor_primary is not None
    sensor_metrics_root = contracts["sensor"][1][0]
    probe_root = contracts["probe"][1][0]
    watch_root = contracts["watch"][0]
    assert watch_root is not None
    meter_surface = schema_response_hex(dt, args.meter_lcnbd)

    rust_meter = os.path.join(args.rust_lib_dir, f"libmeter_module{ext}")
    rust_sensor = os.path.join(args.rust_lib_dir, f"libsensor_module{ext}")
    rust_probe = os.path.join(args.rust_lib_dir, f"libconform_probe_module{ext}")
    rust_watch = os.path.join(args.rust_lib_dir, f"libwatch_module{ext}")

    hashes: dict[str, str] = {}

    def h(path: str) -> str:
        if path not in hashes:
            hashes[path] = blake3_hex(dt, path)
        return hashes[path]

    # ------------------------------------------------------------------
    # 1. Providers (meter shared + sensor confined+async) in both placements
    # ------------------------------------------------------------------
    provider_sets = [("Rust", rust_meter, rust_sensor, rust_probe)]
    if args.cpp_meter and args.cpp_sensor and args.cpp_probe:
        provider_sets.append(("C++", args.cpp_meter, args.cpp_sensor, args.cpp_probe))

    for lang, m_lib, s_lib, _ in provider_sets:
        for hosted in (False, True):
            mode = "hosted_dynamic" if hosted else "direct_dynamic"

            def _providers(hosted: bool = hosted, m_lib: str = m_lib, s_lib: str = s_lib) -> None:
                s = DaemonSession(args.logosd, args.logosctl, args.keep_on_fail)
                failed = True
                try:
                    s.init(
                        modules=[
                            app_module("meter-1", "meter_module", m_lib, h(m_lib), contracts["meter"], hosted=hosted),
                            app_module("sensor-1", "sensor_module", s_lib, h(s_lib), contracts["sensor"], hosted=hosted),
                        ],
                        policy_rules=[
                            allow_cli_provider(meter_root),
                            allow_cli_provider(sensor_primary),
                            allow_cli_provider(sensor_metrics_root),
                            allow_publish("meter-1", meter_root),
                        ],
                    )
                    s.start()
                    assert s.ctl("module", "start", "meter_module", "--instance", "meter-1").returncode == 0
                    assert s.ctl("module", "wait", "meter_module", "--instance", "meter-1").returncode == 0
                    assert s.ctl("module", "start", "sensor_module", "--instance", "sensor-1").returncode == 0
                    assert s.ctl("module", "wait", "sensor_module", "--instance", "sensor-1").returncode == 0

                    code, desc = s.ctl_json("describe", "meter_module")
                    assert code == 0 and desc["status"] == "ok", desc
                    assert desc["result"]["selected"] == meter_root, desc

                    code, res = s.ctl_json("call", "meter_module", "read", "channel=7")
                    assert code == 0 and res["result"]["label"] == "ch7" and res["result"]["reading"]["value"] == 70, res

                    # Declared error channel 13 -> exit 5
                    code, err = s.ctl_json("call", "meter_module", "read", "channel=13")
                    assert code == 5 and err["status"] == "error", (code, err)

                    # Confined + async sensor_module: snapshot -> configure -> snapshot
                    code, snap0 = s.ctl_json("call", "sensor_module", "--contract", sensor_metrics_root, "snapshot")
                    assert code == 0 and snap0["result"]["count"] == 0, (code, snap0)
                    code, cfg = s.ctl_json(
                        "call",
                        "sensor_module",
                        "configure",
                        "--request",
                        '{"settings":{"kind":"sensor","limit":42}}',
                    )
                    assert code == 0 and cfg["status"] == "ok", (code, cfg)
                    code, snap1 = s.ctl_json("call", "sensor_module", "--contract", sensor_metrics_root, "snapshot")
                    assert code == 0 and snap1["result"]["count"] == 1, (code, snap1)

                    assert s.ctl("module", "stop", "meter_module", "--instance", "meter-1").returncode == 0
                    assert s.ctl("module", "stop", "sensor_module", "--instance", "sensor-1").returncode == 0
                    s.wait_state("meter-1", {"loaded", "unloaded"})
                    s.wait_state("sensor-1", {"loaded", "unloaded"})
                    s.stop(expect_ok=True)
                    failed = False
                finally:
                    s.cleanup(failed)

            run_case(f"{lang} providers (meter + confined sensor) [{mode}]", _providers)

    # ------------------------------------------------------------------
    # 2. Panic / exception policy against the real logos-core-nim engine (Fable R8)
    # ------------------------------------------------------------------
    for lang, m_lib, _, p_lib in provider_sets:
        for hosted in (False, True):
            mode = "hosted_dynamic" if hosted else "direct_dynamic"

            def _panic_disabled(hosted: bool = hosted, m_lib: str = m_lib, p_lib: str = p_lib) -> None:
                s = DaemonSession(args.logosd, args.logosctl, args.keep_on_fail)
                failed = True
                try:
                    s.init(
                        modules=[
                            app_module("probe-1", "conform_probe_module", p_lib, h(p_lib), contracts["probe"], hosted=hosted),
                            app_module("meter-1", "meter_module", m_lib, h(m_lib), contracts["meter"], hosted=False),
                        ],
                        policy_rules=[
                            allow_cli_provider(probe_root),
                            allow_cli_provider(meter_root),
                        ],
                        orchestration={"restart": {"kind": "disabled"}},
                    )
                    s.start()
                    assert s.ctl("module", "start", "conform_probe_module", "--instance", "probe-1").returncode == 0
                    assert s.ctl("module", "wait", "conform_probe_module", "--instance", "probe-1").returncode == 0
                    assert s.ctl("module", "start", "meter_module", "--instance", "meter-1").returncode == 0
                    assert s.ctl("module", "wait", "meter_module", "--instance", "meter-1").returncode == 0

                    code, cnt = s.ctl_json("call", "conform_probe_module", "--contract", probe_root, "counts")
                    assert code == 0 and cnt["status"] == "ok", (code, cnt)

                    # Trigger panic/exception -> call returns MODULE_ERROR (exit 5), leaks no SECRET.
                    code, pan = s.ctl_json(
                        "call", "conform_probe_module", "--contract", probe_root, "trigger_panic", "where=handler"
                    )
                    assert code != 0 and pan.get("status") == "error", (code, pan)
                    assert "SECRET" not in json.dumps(pan), f"panic payload leaked: {pan}"

                    # Engine received report_failure -> instance moves to error!
                    st = s.wait_state("probe-1", {"error"}, timeout=30.0)
                    assert st == "error", st

                    # logosd and peer direct_dynamic module survived!
                    assert s.ctl("status").returncode == 0
                    code, mres = s.ctl_json("call", "meter_module", "read", "channel=5")
                    assert code == 0 and mres["result"]["label"] == "ch5" and mres["result"]["reading"]["value"] == 50, mres

                    s.stop(expect_ok=True)
                    failed = False
                finally:
                    s.cleanup(failed)

            run_case(f"{lang} panic policy -> report_failure -> error & logosd survives [{mode}]", _panic_disabled)

            def _panic_restart(hosted: bool = hosted, p_lib: str = p_lib) -> None:
                s = DaemonSession(args.logosd, args.logosctl, args.keep_on_fail)
                failed = True
                try:
                    s.init(
                        modules=[
                            app_module("probe-1", "conform_probe_module", p_lib, h(p_lib), contracts["probe"], hosted=hosted),
                        ],
                        policy_rules=[allow_cli_provider(probe_root)],
                        orchestration={
                            "start": ["probe-1"],
                            "restart": {
                                "kind": "backoff",
                                "initial_delay_ms": 100,
                                "max_delay_ms": 500,
                                "multiplier": 2,
                                "max_attempts": 3,
                                "stable_ms": 5000,
                            },
                        },
                    )
                    s.start()
                    s.wait_state("probe-1", {"ready"}, timeout=30.0)

                    # Verify healthy before panic.
                    code, cnt0 = s.ctl_json("call", "conform_probe_module", "--contract", probe_root, "counts")
                    assert code == 0 and cnt0["status"] == "ok", (code, cnt0)

                    code, pan = s.ctl_json(
                        "call", "conform_probe_module", "--contract", probe_root, "trigger_panic", "where=handler"
                    )
                    assert code != 0 and pan.get("status") == "error", (code, pan)

                    # Wait for restart policy to bring probe-1 back to ready and accept fresh calls!
                    deadline = time.monotonic() + 30.0
                    restarted_ok = False
                    while time.monotonic() < deadline:
                        if s.instance_state("probe-1") == "ready":
                            c2, cnt2 = s.ctl_json("call", "conform_probe_module", "--contract", probe_root, "counts")
                            if c2 == 0 and cnt2.get("status") == "ok":
                                restarted_ok = True
                                break
                        time.sleep(0.1)
                    assert restarted_ok, f"probe-1 did not restart cleanly:\n{s.stderr_text()}"
                    assert s.ctl("status").returncode == 0
                    s.stop(expect_ok=True)
                    failed = False
                finally:
                    s.cleanup(failed)

            run_case(f"{lang} panic policy -> backoff restart restores ready instance [{mode}]", _panic_restart)

    if args.rust_abort_probe:

        def _abort_hosted() -> None:
            s = DaemonSession(args.logosd, args.logosctl, args.keep_on_fail)
            failed = True
            try:
                s.init(
                    modules=[
                        app_module(
                            "probe-abort",
                            "conform_probe_module",
                            args.rust_abort_probe,
                            h(args.rust_abort_probe),
                            contracts["probe"],
                            hosted=True,
                        ),
                        app_module(
                            "meter-peer",
                            "meter_module",
                            rust_meter,
                            h(rust_meter),
                            contracts["meter"],
                            hosted=True,
                        ),
                    ],
                    policy_rules=[
                        allow_cli_provider(probe_root),
                        allow_cli_provider(meter_root),
                    ],
                    orchestration={"restart": {"kind": "disabled"}},
                )
                s.start()
                assert s.ctl("module", "start", "conform_probe_module", "--instance", "probe-abort").returncode == 0
                assert s.ctl("module", "wait", "conform_probe_module", "--instance", "probe-abort").returncode == 0
                assert s.ctl("module", "start", "meter_module", "--instance", "meter-peer").returncode == 0
                assert s.ctl("module", "wait", "meter_module", "--instance", "meter-peer").returncode == 0

                # Calling trigger_panic on a panic=abort module aborts ONLY its own Module Host!
                code, _ = s.ctl_json(
                    "call", "conform_probe_module", "--contract", probe_root, "trigger_panic", "where=handler"
                )
                assert code != 0, "expected aborting module call to fail"

                # probe-abort leaves ready (transitions to error/unloaded), while logosd & meter-peer survive!
                st = s.wait_state("probe-abort", {"error", "unloaded", "loaded"}, timeout=30.0)
                assert st != "ready", st
                assert s.ctl("status").returncode == 0
                code, mres = s.ctl_json("call", "meter_module", "read", "channel=9")
                assert code == 0 and mres["result"]["label"] == "ch9" and mres["result"]["reading"]["value"] == 90, mres
                assert s.instance_state("meter-peer") == "ready"
                s.stop(expect_ok=True)
                failed = False
            finally:
                s.cleanup(failed)

        run_case("panic=abort module ends only its own Module Host [hosted_dynamic]", _abort_hosted)

    # ------------------------------------------------------------------
    # 3. Cross-language routes under logosd (watch_module -> meter_module)
    # ------------------------------------------------------------------
    def run_route_pair(label: str, watch_lib: str, meter_lib: str, hosted: bool) -> None:
        mode = "hosted_dynamic" if hosted else "direct_dynamic"

        def _pair() -> None:
            s = DaemonSession(args.logosd, args.logosctl, args.keep_on_fail)
            failed = True
            try:
                watch_cmd = f"{meter_root}\n{meter_surface}\nnoopen\n"
                s.init(
                    modules=[
                        app_module(
                            "meter-1",
                            "meter_module",
                            meter_lib,
                            h(meter_lib),
                            contracts["meter"],
                            hosted=hosted,
                        ),
                        app_module(
                            "watch-1",
                            "watch_module",
                            watch_lib,
                            h(watch_lib),
                            contracts["watch"],
                            hosted=hosted,
                            state_assignment="watch-1",
                            requires=[meter_root],
                        ),
                    ],
                    policy_rules=[
                        allow_cli_provider(meter_root),
                        allow_cli_provider(watch_root),
                        allow_rc("watch-1", ["close_route", "establish_route", "renew_route"]),
                        allow_all_provider(
                            "watch-1",
                            meter_root,
                            ["call", "discover", "establish-route", "renew-route", "subscribe-event"],
                        ),
                        allow_publish("meter-1", meter_root),
                    ],
                    pre_files={"state/modules/watch-1/watch.cmd": watch_cmd},
                )
                s.start()
                assert s.ctl("module", "start", "meter_module", "--instance", "meter-1").returncode == 0
                assert s.ctl("module", "wait", "meter_module", "--instance", "meter-1").returncode == 0
                assert s.ctl("module", "start", "watch_module", "--instance", "watch-1").returncode == 0
                assert s.ctl("module", "wait", "watch_module", "--instance", "watch-1").returncode == 0

                def probe(op: int, route: int = 0, slot: int = 0, channel: int = 0, value: int = 0) -> dict:
                    c, j = s.ctl_json(
                        "call",
                        "watch_module",
                        "probe",
                        f"op={op}",
                        f"route={route}",
                        f"slot={slot}",
                        f"channel={channel}",
                        f"value={value}",
                    )
                    assert c == 0 and j.get("status") == "ok", f"watch probe op={op} failed: {(c, j)}"
                    return j["result"]

                # op 1: open route to meter_module
                r = probe(1)
                assert r["code"] == 0 and r["value"] >= 1, r

                # op 2: sync call meter.read(channel=7)
                r = probe(2, route=0, channel=7, value=1)
                assert r["code"] == 0 and r["value"] == 70 and r["note"] == "ch7", r

                # op 3 + 14: async prepared call meter.read(channel=8)
                r = probe(3, route=0, channel=8)
                assert r["code"] == 0, r
                slot = r["value"]
                deadline = time.monotonic() + 15.0
                got = None
                while time.monotonic() < deadline:
                    got = probe(14, slot=slot)
                    if got["code"] != 255:
                        break
                    time.sleep(0.05)
                assert got is not None and got["code"] == 0 and got["value"] == 80 and got["note"] == "ch8", got
                assert probe(5, slot=slot)["code"] == 0

                # op 6: subscribe to changed event, trigger publish on meter_module channel=15 -> value 150
                r = probe(6, route=0)
                assert r["code"] == 0, r
                sub_slot = r["value"]
                c_pub, j_pub = s.ctl_json("call", "meter_module", "read", "channel=15")
                assert c_pub == 0 and j_pub["result"]["label"] == "published", (c_pub, j_pub)

                deadline = time.monotonic() + 15.0
                heard = None
                while time.monotonic() < deadline:
                    heard = probe(13)
                    if "heard 1" in heard["note"]:
                        break
                    time.sleep(0.05)
                assert heard is not None and "heard 1" in heard["note"] and heard["value"] == 150, heard

                # op 7: unsubscribe, op 11: renew route, op 10: close route
                assert probe(7, slot=sub_slot)["code"] == 0
                assert probe(11, route=0)["code"] == 0
                assert probe(10, route=0)["code"] == 0

                s.stop(expect_ok=True)
                failed = False
            finally:
                s.cleanup(failed)

        run_case(f"Route {label} [{mode}]", _pair)

    for hosted in (False, True):
        run_route_pair("Rust watch -> Rust meter", rust_watch, rust_meter, hosted)
        if args.nim_meter:
            run_route_pair("Rust watch -> Nim meter", rust_watch, args.nim_meter, hosted)
        if args.nim_watch:
            run_route_pair("Nim watch -> Rust meter", args.nim_watch, rust_meter, hosted)
        if args.cpp_meter:
            run_route_pair("Rust watch -> C++ meter", rust_watch, args.cpp_meter, hosted)
            if args.nim_watch:
                run_route_pair("Nim watch -> C++ meter", args.nim_watch, args.cpp_meter, hosted)
        if args.cpp_watch:
            run_route_pair("C++ watch -> Rust meter", args.cpp_watch, rust_meter, hosted)
            if args.nim_meter:
                run_route_pair("C++ watch -> Nim meter", args.cpp_watch, args.nim_meter, hosted)
            if args.cpp_meter:
                run_route_pair("C++ watch -> C++ meter", args.cpp_watch, args.cpp_meter, hosted)

    print("HOSTED_ACCEPTANCE_ALL_OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
