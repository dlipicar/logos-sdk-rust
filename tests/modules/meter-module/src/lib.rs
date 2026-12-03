//! Shared-mode Rust `meter_module` conformance fixture (stepSDK-plan §6.2, §7.1 R3).

#[rustfmt::skip]
#[path = "../../../goldens/rendered/meter_module/meter_module_types.rs"]
pub mod meter_module_types;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/meter_module/meter_module_provider.rs"]
pub mod meter_module_provider;
#[rustfmt::skip]
#[path = "../../../goldens/rendered/meter_module/meter_module_module.rs"]
pub mod meter_module_module;

/// Bridges exported C symbols to the shared-mode Rust provider runtime.
pub type Hooks = logos_sdk::provider::SharedHooks<meter_module_provider::Runtime<imp::Meter>>;

#[forbid(unsafe_code)]
mod imp {
    use super::meter_module_provider::Provider;
    use super::meter_module_types::meter::{ChangedEvent, ReadRequest, ReadResponse, Reading};
    use logos_sdk::failure::{ErrorCode, Failure};
    use logos_sdk::provider::{ModuleInit, Services};
    use logos_sdk::typed::BoundedText;
    use std::path::Path;
    use std::sync::atomic::{AtomicU64, Ordering};

    #[derive(Debug)]
    pub struct Meter {
        services: Services,
        state_dir: Option<String>,
        reads: AtomicU64,
    }

    impl Provider for Meter {
        fn init(init: ModuleInit) -> Result<Self, Failure> {
            if init.state_dir.as_deref() == Some("/refuse") {
                return Err(Failure::module("the state directory says no"));
            }
            Ok(Meter {
                services: init.services,
                state_dir: init.state_dir,
                reads: AtomicU64::new(0),
            })
        }

        fn read(&self, request: ReadRequest) -> Result<ReadResponse, Failure> {
            let count = self.reads.fetch_add(1, Ordering::SeqCst) + 1;
            let c = request.channel;
            match c {
                13 => Err(Failure::module("channel 13 is broken")),
                14 => {
                    // Return a response containing U+0000 in an unconstrained tstr so the
                    // response validator refuses it with MODULE_ERROR.
                    Ok(ReadResponse {
                        label: BoundedText::new("bad").expect("valid label"),
                        reading: Reading { label: Some(String::from("a\0b")), value: 0 },
                    })
                }
                15 => {
                    self.services.publish(&ChangedEvent { value: 150 })?;
                    Ok(ReadResponse {
                        label: BoundedText::new("published").expect("valid"),
                        reading: Reading { label: None, value: 15 },
                    })
                }
                16 => Err(Failure::bare(ErrorCode::Ok)),
                17 => {
                    let who = self.services.caller()?;
                    match self.services.publish_scoped(&ChangedEvent { value: 170 }) {
                        Ok(()) => Ok(ReadResponse {
                            label: BoundedText::new(
                                who.module_instance.unwrap_or_else(|| "system".into()),
                            )
                            .map_err(|_| Failure::module("label bounds"))?,
                            reading: Reading {
                                label: Some(who.runtime_instance),
                                value: u64::from(self.services.is_cancelled()),
                            },
                        }),
                        Err(e) => Ok(ReadResponse {
                            label: BoundedText::new("refused").expect("valid"),
                            reading: Reading { label: None, value: e.code().raw().0 as u64 },
                        }),
                    }
                }
                18 => {
                    let who = self.services.caller()?;
                    Ok(ReadResponse {
                        label: BoundedText::new(
                            who.module_instance.unwrap_or_else(|| "system".into()),
                        )
                        .map_err(|_| Failure::module("label bounds"))?,
                        reading: Reading {
                            label: Some(who.runtime_instance),
                            value: u64::from(self.services.is_cancelled()),
                        },
                    })
                }
                20 => {
                    let tail = self
                        .state_dir
                        .as_deref()
                        .and_then(|p| Path::new(p).file_name())
                        .and_then(|s| s.to_str())
                        .unwrap_or("none");
                    Ok(ReadResponse {
                        label: BoundedText::new(tail)
                            .unwrap_or_else(|_| BoundedText::new("none").expect("valid")),
                        reading: Reading { label: None, value: count },
                    })
                }
                24 => {
                    self.services.publish(&ChangedEvent { value: 0x6C63_6E32 })?;
                    self.services.publish_scoped(&ChangedEvent { value: 0x6C63_6E33 })?;
                    Ok(ReadResponse {
                        label: BoundedText::new("ch24").expect("valid"),
                        reading: Reading { label: None, value: 240 },
                    })
                }
                25 => {
                    let services = self.services.clone();
                    let handle = std::thread::spawn(move || {
                        let _ = services.publish(&ChangedEvent { value: 250 });
                    });
                    let _ = handle.join();
                    Ok(ReadResponse {
                        label: BoundedText::new("ch25").expect("valid"),
                        reading: Reading { label: None, value: 250 },
                    })
                }
                26 => {
                    let unknown = self.services.publish_encoded(c"meter.unknown_event", &[0xA0]);
                    let text = self.services.publish_encoded(
                        c"meter.changed_event",
                        &[0xA1, 0x65, b'v', b'a', b'l', b'u', b'e', 0x61, b'x'],
                    );
                    let valid = self.services.publish(&ChangedEvent { value: 260 });
                    let mut bits = 0u64;
                    if matches!(unknown, Err(ref e) if e.code() == ErrorCode::InvalidParams) {
                        bits |= 1;
                    }
                    if matches!(text, Err(ref e) if e.code() == ErrorCode::InvalidParams) {
                        bits |= 2;
                    }
                    if valid.is_ok() {
                        bits |= 4;
                    }
                    Ok(ReadResponse {
                        label: BoundedText::new("ch26").expect("valid"),
                        reading: Reading { label: None, value: bits },
                    })
                }
                9001 => Err(Failure::new(ErrorCode::Timeout, "channel 9001 is slow")),
                9002 => Err(Failure::new(ErrorCode::NotReady, "channel 9002 is not ready")),
                9003 => Err(Failure::new(ErrorCode::NotAuthorised, "channel 9003 says no")),
                9004 => Err(Failure::new(ErrorCode::Transport, "channel 9004 lost its link")),
                9005 => Err(Failure::new(ErrorCode::Cancelled, "channel 9005 was not cancelled")),
                _ => Ok(ReadResponse {
                    label: BoundedText::new(format!("ch{c}")).expect("ch + u32 fits 1..=64"),
                    reading: Reading { label: None, value: u64::from(c) * 10 },
                }),
            }
        }
    }
}
