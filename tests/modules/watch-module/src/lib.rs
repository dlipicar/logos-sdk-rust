//! Rust `watch_module` consumer conformance fixture (stepSDK-plan §6.2, §7.1 R5).
//!
//! Consumes `meter_module` through `logos_sdk::consumer::RouteSet` and the generated
//! `meter_module_client::Client`, proving all 5 `standin` end-report orders and G339's
//! 1024-event delivery bound under `lcn-conform consumer --delivery-bound`.

#[rustfmt::skip]
#[path = "generated/watch_module_types.rs"]
pub mod watch_module_types;
#[rustfmt::skip]
#[path = "generated/watch_module_provider.rs"]
pub mod watch_module_provider;
#[rustfmt::skip]
#[path = "generated/watch_module_module.rs"]
pub mod watch_module_module;

#[rustfmt::skip]
#[path = "../../../goldens/rendered/meter_module/meter_module_types.rs"]
pub mod meter_module_types;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/meter_module/meter_module_client.rs"]
pub mod meter_module_client;

/// Bridges exported C symbols to the shared-mode Rust provider runtime.
pub type Hooks = logos_sdk::provider::SharedHooks<watch_module_provider::Runtime<imp::Watch>>;

#[forbid(unsafe_code)]
mod imp {
    use super::meter_module_client::Client as MeterClient;
    use super::meter_module_types::meter::{ChangedEvent, ReadRequest};
    use super::watch_module_provider::Provider;
    use super::watch_module_types::watch::{ProbeRequest, ProbeResponse};
    use logos_sdk::consumer::{PreparedCall, Route, RouteSet, Subscription};
    use logos_sdk::failure::{ErrorCode, Failure};
    use logos_sdk::provider::ModuleInit;
    use logos_sdk::runtime_control::logos::runtime_control::{
        ProviderRequirementCardinality, Reason, ReportFailureRequest, ReportFailureResponse,
    };
    use logos_sdk::typed::BoundedText;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    const PENDING: u32 = 255;

    #[derive(Debug)]
    struct CallSlot {
        call: Mutex<Option<PreparedCall>>,
        code: AtomicU32,
        value: AtomicU64,
        label: Mutex<String>,
    }

    #[derive(Debug)]
    struct Counters {
        held: AtomicBool,
        holding: AtomicUsize,
        heard: AtomicUsize,
        last: AtomicU64,
        done: [AtomicUsize; 16],
        ends: [AtomicUsize; 16],
        sub_ends: [AtomicUsize; 16],
    }

    impl Counters {
        fn new() -> Arc<Self> {
            Arc::new(Counters {
                held: AtomicBool::new(false),
                holding: AtomicUsize::new(0),
                heard: AtomicUsize::new(0),
                last: AtomicU64::new(0),
                done: std::array::from_fn(|_| AtomicUsize::new(0)),
                ends: std::array::from_fn(|_| AtomicUsize::new(0)),
                sub_ends: std::array::from_fn(|_| AtomicUsize::new(0)),
            })
        }

        fn bump(arr: &[AtomicUsize; 16], code: u32) {
            let idx = (code as usize).min(15);
            arr[idx].fetch_add(1, Ordering::SeqCst);
        }

        fn summary(arr: &[AtomicUsize; 16]) -> String {
            let mut s = String::new();
            for (i, a) in arr.iter().enumerate() {
                let n = a.load(Ordering::SeqCst);
                if n > 0 {
                    s.push_str(&format!(" {i}:{n}"));
                }
            }
            s
        }

        fn note(&self) -> String {
            format!(
                "done{} | heard {} | holding {} | ends{} | subends{}",
                Self::summary(&self.done),
                self.heard.load(Ordering::SeqCst),
                self.holding.load(Ordering::SeqCst),
                Self::summary(&self.ends),
                Self::summary(&self.sub_ends),
            )
        }
    }

    #[derive(Debug)]
    pub struct Watch {
        set: RouteSet,
        root: [u8; 32],
        schema: Vec<u8>,
        all: bool,
        state_dir: PathBuf,
        counters: Arc<Counters>,
        routes: Mutex<Vec<(Option<Route>, String)>>,
        calls: Mutex<Vec<Arc<CallSlot>>>,
        subs: Mutex<Vec<Subscription>>,
    }

    fn parse_hex(s: &str) -> Result<Vec<u8>, String> {
        let hex = s.trim();
        if hex.len() % 2 != 0 {
            return Err("odd hex length".into());
        }
        let mut out = Vec::with_capacity(hex.len() / 2);
        let bytes = hex.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let pair = std::str::from_utf8(&bytes[i..i + 2]).map_err(|_| "non-utf8 hex")?;
            let b = u8::from_str_radix(pair, 16).map_err(|_| "invalid hex digit")?;
            out.push(b);
            i += 2;
        }
        Ok(out)
    }

    fn code_of(f: &Failure) -> u32 {
        f.code().raw().0 as u32
    }

    fn answer(code: u32, value: u64, note: impl Into<String>) -> ProbeResponse {
        let mut s = note.into();
        if s.len() > 512 {
            let mut end = 512;
            while end > 0 && !s.is_char_boundary(end) {
                end -= 1;
            }
            s.truncate(end);
        }
        let note_bt = BoundedText::<0, 512>::new(s)
            .unwrap_or_else(|_| BoundedText::<0, 512>::new("").expect("empty"));
        ProbeResponse { code, note: note_bt, value }
    }

    impl Watch {
        fn open_routes(&self) -> Result<(u64, String), Failure> {
            let card = if self.all {
                ProviderRequirementCardinality::AllRuntimeVisible
            } else {
                ProviderRequirementCardinality::Single
            };
            let counters = Arc::clone(&self.counters);
            let opened = self.set.open_route(
                self.root,
                &self.schema,
                card,
                Some(Box::new(move |code: ErrorCode| {
                    Counters::bump(&counters.ends, code.raw().0 as u32);
                })),
            )?;
            let mut ids = Vec::new();
            let mut routes_guard = self.routes.lock().unwrap_or_else(|p| p.into_inner());
            for o in opened.routes {
                let rid = o.record.route.0.as_str().to_owned();
                match o.handle {
                    Ok(h) => {
                        ids.push(rid.clone());
                        routes_guard.push((Some(h), rid));
                    }
                    Err(e) => {
                        ids.push(format!("{rid}!{}", code_of(&e)));
                    }
                }
            }
            let count = ids.len() as u64;
            if opened.partial {
                ids.push("partial".into());
            }
            Ok((count, ids.join(" ")))
        }

        fn route_at(&self, idx: u32) -> Result<Route, Failure> {
            let g = self.routes.lock().unwrap_or_else(|p| p.into_inner());
            g.get(idx as usize)
                .and_then(|(r, _)| r.clone())
                .ok_or_else(|| Failure::new(ErrorCode::InvalidParams, format!("no route {idx}")))
        }

        fn route_id_at(&self, idx: u32) -> Result<String, Failure> {
            let g = self.routes.lock().unwrap_or_else(|p| p.into_inner());
            g.get(idx as usize)
                .map(|(_, id)| id.clone())
                .ok_or_else(|| Failure::new(ErrorCode::InvalidParams, format!("no route {idx}")))
        }

        fn prepared(
            &self,
            request: &ProbeRequest,
            cancel_first: bool,
        ) -> Result<ProbeResponse, Failure> {
            let route = self.route_at(request.route)?;
            let client = MeterClient::new(route);
            let slot = Arc::new(CallSlot {
                call: Mutex::new(None),
                code: AtomicU32::new(PENDING),
                value: AtomicU64::new(0),
                label: Mutex::new(String::new()),
            });
            let slot_idx = {
                let mut g = self.calls.lock().unwrap_or_else(|p| p.into_inner());
                let idx = g.len() as u64;
                g.push(Arc::clone(&slot));
                idx
            };
            let timeout = if request.value > 0 { Some(request.value) } else { None };
            let slot_cb = Arc::clone(&slot);
            let counters = Arc::clone(&self.counters);
            let req = ReadRequest { channel: request.channel };
            let prep = client.prepare_read(&req, timeout, move |outcome| {
                let c = match outcome {
                    Ok(resp) => {
                        slot_cb.value.store(resp.reading.value, Ordering::SeqCst);
                        *slot_cb.label.lock().unwrap_or_else(|p| p.into_inner()) =
                            resp.label.as_str().to_owned();
                        0
                    }
                    Err(e) => code_of(&e),
                };
                Counters::bump(&counters.done, c);
                slot_cb.code.store(c, Ordering::Release);
            });
            let call = match prep {
                Ok(c) => c,
                Err(e) => {
                    let c = code_of(&e);
                    slot.code.store(c, Ordering::Release);
                    return Ok(answer(c, slot_idx, ""));
                }
            };
            if cancel_first {
                call.cancel();
            }
            call.submit();
            *slot.call.lock().unwrap_or_else(|p| p.into_inner()) = Some(call);
            Ok(answer(0, slot_idx, ""))
        }
    }

    impl Provider for Watch {
        fn init(init: ModuleInit) -> Result<Self, Failure> {
            let dir = init
                .state_dir
                .ok_or_else(|| Failure::new(ErrorCode::InvalidParams, "no state directory"))?;
            let state_dir = PathBuf::from(&dir);
            let cmd_text = std::fs::read_to_string(state_dir.join("watch.cmd"))
                .map_err(|e| Failure::new(ErrorCode::InvalidParams, format!("watch.cmd: {e}")))?;
            let words: Vec<&str> = cmd_text.lines().collect();
            if words.len() < 2 {
                return Err(Failure::new(
                    ErrorCode::InvalidParams,
                    "watch.cmd: a root and a schema",
                ));
            }
            let root_vec = parse_hex(words[0])
                .map_err(|e| Failure::new(ErrorCode::InvalidParams, format!("the root: {e}")))?;
            let schema = parse_hex(words[1])
                .map_err(|e| Failure::new(ErrorCode::InvalidParams, format!("the schema: {e}")))?;
            let root: [u8; 32] = root_vec
                .try_into()
                .map_err(|_| Failure::new(ErrorCode::InvalidParams, "watch.cmd: a 32-byte root"))?;
            if schema.is_empty() {
                return Err(Failure::new(ErrorCode::InvalidParams, "watch.cmd: non-empty schema"));
            }
            let all = words[2..].contains(&"all");
            let noopen = words[2..].contains(&"noopen");
            let set = RouteSet::new(init.services)?;
            let watch = Watch {
                set,
                root,
                schema,
                all,
                state_dir,
                counters: Counters::new(),
                routes: Mutex::new(Vec::new()),
                calls: Mutex::new(Vec::new()),
                subs: Mutex::new(Vec::new()),
            };
            if !noopen {
                if let Err(e) = watch.open_routes() {
                    watch.set.close();
                    return Err(e);
                }
            }
            Ok(watch)
        }

        fn destroy(self) {
            // Release all prepared calls, subscriptions, and route handles before writing counts.
            {
                let mut g = self.calls.lock().unwrap_or_else(|p| p.into_inner());
                g.clear();
            }
            {
                let mut g = self.subs.lock().unwrap_or_else(|p| p.into_inner());
                for s in g.drain(..) {
                    let _ = s.unsubscribe();
                }
            }
            self.set.close();
            let summary = format!(
                "{}\n{}\n",
                self.counters.note(),
                self.counters.last.load(Ordering::SeqCst)
            );
            let _ = std::fs::write(self.state_dir.join("watch.counts"), summary);
        }

        fn probe(&self, request: ProbeRequest) -> Result<ProbeResponse, Failure> {
            match request.op {
                1 => match self.open_routes() {
                    Ok((n, ids)) => Ok(answer(0, n, ids)),
                    Err(e) => Ok(answer(code_of(&e), 0, e.message().unwrap_or(""))),
                },
                2 => {
                    let route = self.route_at(request.route)?;
                    let client = MeterClient::new(route);
                    let count = if request.value > 0 { request.value } else { 1 };
                    let mut last_val = 0u64;
                    let mut last_label = String::new();
                    for _ in 0..count {
                        let req = ReadRequest { channel: request.channel };
                        match client.read(&req) {
                            Ok(resp) => {
                                last_val = resp.reading.value;
                                last_label = resp.label.as_str().to_owned();
                            }
                            Err(e) => {
                                return Ok(answer(code_of(&e), 0, e.message().unwrap_or("")));
                            }
                        }
                    }
                    Ok(answer(0, last_val, last_label))
                }
                3 => self.prepared(&request, false),
                4 => {
                    let slot = {
                        let g = self.calls.lock().unwrap_or_else(|p| p.into_inner());
                        g.get(request.slot as usize).cloned()
                    }
                    .ok_or_else(|| Failure::new(ErrorCode::InvalidParams, "no slot"))?;
                    if let Some(c) = slot.call.lock().unwrap_or_else(|p| p.into_inner()).as_ref() {
                        c.cancel();
                    }
                    Ok(answer(0, 0, ""))
                }
                5 => {
                    let slot = {
                        let g = self.calls.lock().unwrap_or_else(|p| p.into_inner());
                        g.get(request.slot as usize).cloned()
                    }
                    .ok_or_else(|| Failure::new(ErrorCode::InvalidParams, "no slot"))?;
                    if let Some(c) = slot.call.lock().unwrap_or_else(|p| p.into_inner()).take() {
                        c.release();
                    }
                    Ok(answer(0, 0, ""))
                }
                6 => {
                    let route = self.route_at(request.route)?;
                    let client = MeterClient::new(route);
                    let c_ev = Arc::clone(&self.counters);
                    let c_end = Arc::clone(&self.counters);
                    let sub = match client.subscribe_changed_event(
                        move |ev: ChangedEvent| {
                            c_ev.heard.fetch_add(1, Ordering::SeqCst);
                            c_ev.last.store(ev.value, Ordering::SeqCst);
                            c_ev.holding.fetch_add(1, Ordering::SeqCst);
                            while c_ev.held.load(Ordering::SeqCst) {
                                std::thread::sleep(Duration::from_millis(1));
                            }
                            c_ev.holding.fetch_sub(1, Ordering::SeqCst);
                        },
                        Some(Box::new(move |reason: ErrorCode| {
                            Counters::bump(&c_end.sub_ends, reason.raw().0 as u32);
                        })),
                    ) {
                        Ok(s) => s,
                        Err(e) => return Ok(answer(code_of(&e), 0, "")),
                    };
                    let mut g = self.subs.lock().unwrap_or_else(|p| p.into_inner());
                    let idx = g.len() as u64;
                    g.push(sub);
                    Ok(answer(0, idx, ""))
                }
                7 => {
                    let sub = {
                        let g = self.subs.lock().unwrap_or_else(|p| p.into_inner());
                        g.get(request.slot as usize).cloned()
                    }
                    .ok_or_else(|| Failure::new(ErrorCode::InvalidParams, "no subscription"))?;
                    let code = match sub.unsubscribe() {
                        Ok(()) => 0,
                        Err(e) => code_of(&e),
                    };
                    Ok(answer(code, 0, ""))
                }
                8 => {
                    self.counters.held.store(true, Ordering::SeqCst);
                    Ok(answer(0, 0, ""))
                }
                9 => {
                    self.counters.held.store(false, Ordering::SeqCst);
                    Ok(answer(0, 0, ""))
                }
                10 => {
                    let rid = self.route_id_at(request.route)?;
                    let code = match self.set.close_route(&rid, None) {
                        Ok(_) => 0,
                        Err(e) => code_of(&e),
                    };
                    Ok(answer(code, 0, ""))
                }
                11 => {
                    let rid = self.route_id_at(request.route)?;
                    match self.set.renew_route(&rid) {
                        Ok(rec) => Ok(answer(0, 0, rec.route.0.as_str())),
                        Err(e) => Ok(answer(code_of(&e), 0, "")),
                    }
                }
                12 => {
                    let reported = Arc::new(AtomicU32::new(0));
                    let rep_cb = Arc::clone(&reported);
                    let reason_text =
                        BoundedText::<0, 512>::new(format!("watch-{}", request.value))
                            .map_err(|_| Failure::new(ErrorCode::InvalidParams, "reason"))?;
                    let req = ReportFailureRequest { reason: Some(Reason(reason_text)) };
                    let call = match self
                        .set
                        .prepare_rc_typed::<ReportFailureRequest, ReportFailureResponse>(
                            "report_failure",
                            &req,
                            None,
                            move |outcome| {
                                let c = match outcome {
                                    Ok(_) => 0,
                                    Err(e) => code_of(&e),
                                };
                                rep_cb.store(c + 1, Ordering::SeqCst);
                            },
                        ) {
                        Ok(c) => c,
                        Err(e) => return Ok(answer(code_of(&e), 0, "")),
                    };
                    call.submit();
                    while reported.load(Ordering::SeqCst) == 0 {
                        std::thread::sleep(Duration::from_millis(1));
                    }
                    let code = reported.load(Ordering::SeqCst) - 1;
                    call.release();
                    Ok(answer(code, 0, ""))
                }
                13 => {
                    Ok(answer(0, self.counters.last.load(Ordering::SeqCst), self.counters.note()))
                }
                14 => {
                    let slot = {
                        let g = self.calls.lock().unwrap_or_else(|p| p.into_inner());
                        g.get(request.slot as usize).cloned()
                    }
                    .ok_or_else(|| Failure::new(ErrorCode::InvalidParams, "no slot"))?;
                    let c = slot.code.load(Ordering::Acquire);
                    if c == PENDING {
                        return Ok(answer(PENDING, 0, ""));
                    }
                    let lbl = slot.label.lock().unwrap_or_else(|p| p.into_inner()).clone();
                    Ok(answer(c, slot.value.load(Ordering::SeqCst), lbl))
                }
                15 => {
                    let route = {
                        let mut g = self.routes.lock().unwrap_or_else(|p| p.into_inner());
                        g.get_mut(request.route as usize).and_then(|(r, _)| r.take())
                    }
                    .ok_or_else(|| Failure::new(ErrorCode::InvalidParams, "no route"))?;
                    route.release();
                    Ok(answer(0, 0, ""))
                }
                16 => self.prepared(&request, true),
                other => Err(Failure::new(ErrorCode::InvalidParams, format!("no op {other}"))),
            }
        }
    }
}
