mod core;
mod ui;
use crate::core::*;
use anyhow::Result;
fn main() -> Result<()> {
    let store = Store::new()?;
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    #[cfg(windows)]
    if args.is_empty() {
        #[link(name = "kernel32")]
        extern "system" {
            fn FreeConsole() -> i32;
        }
        unsafe {
            FreeConsole();
        }
    }
    match args.first().and_then(|s| s.to_str()) {
        Some("--version") => println!("AgyDesk {}", env!("CARGO_PKG_VERSION")),
        Some("refresh") => store.refresh(
            store
                .active()
                .ok_or_else(|| anyhow::anyhow!("Select an account first"))?,
            false,
        )?,
        Some("terminal") => std::process::exit(store.terminal(&args[1..])?),
        Some(_) => std::process::exit(store.terminal(&args)?),
        None => ui::show(store).map_err(|e| anyhow::anyhow!("{e}"))?,
    }
    Ok(())
}
