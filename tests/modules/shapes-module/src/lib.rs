//! Shared-mode Rust `shapes_module` conformance fixture (stepSDK-plan §6.2, §7.1 R3).

#[rustfmt::skip]
#[path = "../../../goldens/rendered/shapes_module/shapes_module_types.rs"]
pub mod shapes_module_types;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/shapes_module/shapes_module_provider.rs"]
pub mod shapes_module_provider;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/shapes_module/shapes_module_module.rs"]
pub mod shapes_module_module;

/// Bridges exported C symbols to the shared-mode Rust provider runtime.
pub type Hooks = logos_sdk::provider::SharedHooks<shapes_module_provider::Runtime<imp::Shapes>>;

#[forbid(unsafe_code)]
mod imp {
    use super::shapes_module_provider::Provider;
    use super::shapes_module_types::shapes::{
        Entry, Entry_Dir, Entry_File, Leaf, PickRequest, PickResponse, PickResponse_True,
        PingRequest, PingResponse, ReflectRequest, ReflectRequest_F_Item, ReflectRequest_G,
        ReflectRequest_G_Tuple1, ReflectRequest_G_Tuple2, ReflectRequest_H, ReflectRequest_V,
        ReflectResponse, ReflectResponse_F_Item, ReflectResponse_G, ReflectResponse_G_Tuple1,
        ReflectResponse_G_Tuple2, ReflectResponse_H, ReflectResponse_V, Tree,
    };
    use logos_sdk::failure::Failure;
    use logos_sdk::provider::ModuleInit;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[derive(Debug)]
    pub struct Shapes {
        pings: AtomicU64,
        calls: AtomicU64,
    }

    impl Provider for Shapes {
        fn init(_init: ModuleInit) -> Result<Self, Failure> {
            Ok(Shapes { pings: AtomicU64::new(0), calls: AtomicU64::new(0) })
        }

        fn reflect(&self, req: ReflectRequest) -> Result<ReflectResponse, Failure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if req.b == 13 {
                return Err(Failure::module("thirteen"));
            }
            let c = if req.b == 14 { String::from("bad\0tstr") } else { req.c };
            let u = if req.b == 15 {
                Tree { kids: Vec::new(), left: Some(Box::new(req.u)), tag: Leaf, twin: None }
            } else {
                req.u
            };
            let g = match req.g {
                ReflectRequest_G::Tuple1(ReflectRequest_G_Tuple1(x)) => {
                    ReflectResponse_G::Tuple1(ReflectResponse_G_Tuple1(x))
                }
                ReflectRequest_G::Tuple2(ReflectRequest_G_Tuple2(x, y)) => {
                    ReflectResponse_G::Tuple2(ReflectResponse_G_Tuple2(x, y))
                }
                ReflectRequest_G::ShapesValue(v) => ReflectResponse_G::ShapesValue(v),
            };
            let h = req.h.map(|ReflectRequest_H(x, y)| ReflectResponse_H(x, y));
            let f = req
                .f
                .into_iter()
                .map(|ReflectRequest_F_Item(x, y)| ReflectResponse_F_Item(x, y))
                .collect();
            let v = {
                let ReflectRequest_V { w, x } = req.v;
                ReflectResponse_V { w, x }
            };
            Ok(ReflectResponse {
                b: req.b,
                c,
                d: req.d,
                e: req.e,
                f,
                g,
                h,
                i: req.i,
                j: req.j,
                l: req.l,
                m: req.m,
                n: req.n,
                o: req.o,
                p: req.p,
                q: req.q,
                r: req.r,
                s: req.s,
                t: req.t,
                u,
                v,
                y: req.y,
                z: req.z,
            })
        }

        fn pick(&self, req: PickRequest) -> Result<PickResponse, Failure> {
            self.calls.fetch_add(1, Ordering::SeqCst);
            match req {
                PickRequest::Id(x) => {
                    if x.id == 0 {
                        Ok(PickResponse::False(
                            super::shapes_module_types::shapes::PickResponse_False {},
                        ))
                    } else {
                        Ok(PickResponse::True(PickResponse_True {
                            entry: Entry::File(Entry_File { path: format!("/id/{}", x.id) }),
                        }))
                    }
                }
                PickRequest::Name(x) => Ok(PickResponse::True(PickResponse_True {
                    entry: Entry::Dir(Entry_Dir {
                        entries: vec![x.name.clone(), x.name.clone()],
                        path: format!("/{}", x.name),
                    }),
                })),
            }
        }

        fn ping(&self, _req: PingRequest) -> Result<PingResponse, Failure> {
            self.pings.fetch_add(1, Ordering::SeqCst);
            Ok(PingResponse {})
        }
    }
}
