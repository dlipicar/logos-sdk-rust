//! What `tests/panic_hook.rs` builds with `panic = "abort"`: a panic there runs the hook and ends the
//! process, so the hook is the only code of the SDK's that runs.

use logos_sdk::panic::{HookScope, catch, reinstall_panic_hook};

fn main() {
    let token = std::env::args().nth(2).expect("what the panic says");
    catch(|| ()).unwrap();
    // A library's own hook, which prints every payload.
    std::panic::set_hook(Box::new(|info| {
        eprintln!("library: {:?}", info.payload().downcast_ref::<String>());
    }));
    reinstall_panic_hook(HookScope::WholeLibrary);
    match std::env::args().nth(1).as_deref() {
        Some("guarded") => drop(catch(|| panic!("{token}"))),
        Some("thread") => drop(std::thread::spawn(move || panic!("{token}")).join()),
        _ => panic!("no such probe"),
    }
    println!("still running");
}
