# Rust desktop development

[简体中文](development.zh-CN.md) · [Home](../README.en.md)

Use stable Rust, Cargo and a native C compiler. Use MSVC on Windows, Xcode Command Line Tools on Mac or build tools, pkg-config and OpenGL on Linux. The installed agy must support structured usage output.

- `src/main.rs` dispatches the GUI, `refresh` and `terminal`.
- `src/core.rs` handles profiles, CLI child processes, config links, SQLite snapshots and caching. Switching copies the latest indexed local conversation across profiles. Test in temporary directories.
- `src/ui.rs` implements the bilingual desktop, cards and tray. The main window works without a Linux StatusNotifier host.
- `scripts/engine.py` forwards legacy Mac shell calls. The previous Swift and Python implementations remain as regression references outside the app.

```sh
cargo fmt --check
cargo test --locked
cargo build --release --locked
cargo run --locked
```

| OS | Package |
| --- | --- |
| macOS | `./scripts/package.sh` |
| Windows | `python scripts/portable.py windows target/release/agydesk.exe` |
| Linux | `python3 scripts/portable.py linux target/release/agydesk` |

## Desktop smoke tests

Run `cargo test --locked` with rustc on PATH. The tests compile a small offline CLI fixture and use temporary profiles, synthetic usage and disposable SQLite databases. On macOS, also run `cargo test --locked --features portable-preview` to cover the portable fonts.

After packaging, `python3 tests/package_smoke.py` checks the archive checksum and executable version. The CI job adds `--gui`, waits eight seconds and checks for a main window. Windows uses wgpu, macOS uses CoreGraphics to verify window visibility and Linux tests X11 in Xvfb with x11-utils and libxkbcommon-x11-0. Linux CLI version checks also run without a display. No live Google account is needed.

## Releases

Use one tag and one Release named `vX.Y.Z` per version. Run `python3 -B scripts/release.py --check-published` after fetching tags, then `python3 -B scripts/release.py` on Apple Silicon. For a patch release, use `python3 -B scripts/release.py --patch` instead. The minor digit rolls over from 9 to the next major. Add bilingual changes to `docs/releases/vX.Y.Z.md` and commit with the version files. Documentation alone does not bump the version.

Each native runner tests the Rust code, builds a package and launches the extracted binary with `--version`. On macOS, collect all three ZIPs and matching checksums under `build/` and run `python3 -B scripts/publish.py --verify-only`. Verify checksums, architecture, font files, the Mac signature and the public file list before publishing. The initial three-part release requires a separate review. Later versions publish automatically from main. Never include account files, tokens, private settings, logs or conversations in packages.
