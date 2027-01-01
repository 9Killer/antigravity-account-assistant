mod core;
mod ui;
use crate::core::*;
use anyhow::Result;
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|arg| arg == "--version") {
        println!("AgyDesk {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    #[cfg(target_os = "linux")]
    if args.is_empty() {
        check_linux_display()?;
    }
    let store = Store::new()?;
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

#[cfg(target_os = "linux")]
fn check_linux_display() -> Result<()> {
    let present = |name: &str| std::env::var_os(name).is_some_and(|val| !val.is_empty());
    let wayland = present("WAYLAND_DISPLAY") || present("WAYLAND_SOCKET");
    let zh = sys_locale::get_locale()
        .unwrap_or_default()
        .starts_with("zh");
    anyhow::ensure!(
        wayland || present("DISPLAY"),
        "{}",
        if zh {
            "请在图形桌面中启动账号助手。"
        } else {
            "Start AgyDesk from an X11 or Wayland desktop."
        }
    );
    let common = xkbcommon_dl::xkbcommon_option().is_some()
        && xkbcommon_dl::xkbcommon_compose_option().is_some();
    anyhow::ensure!(
        common && (wayland || xkbcommon_dl::x11::xkbcommon_x11_option().is_some()),
        "{}",
        if zh {
            "缺少键盘运行库。Debian/Ubuntu 请安装 libxkbcommon0 和 libxkbcommon-x11-0。"
        } else {
            "Keyboard libraries missing. On Debian/Ubuntu install libxkbcommon0 and libxkbcommon-x11-0."
        }
    );
    Ok(())
}
