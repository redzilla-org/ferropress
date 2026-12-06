# Ferropress

Ferropress is a Rust-native web platform compatible with WordPress. Its goal is to run existing WordPress
sites, plugins and themes **unchanged, without any PHP runtime installed**: WordPress behavior is
implemented natively in Rust, and plugin/theme PHP source is executed by a PHP engine written in Rust.

> **Status:** mothballed 2026-11-30. Nothing here is production-ready, and no plugin or theme is certified yet.

## Mothballed: what's left

All work, phases p1 to p13, is on the `lambda-port` branch. `main` is behind it. The old phase branches are
all contained in `lambda-port`. To restore one, run `git branch <name> <sha>`; the SHAs are recorded in the
2026-11-30 consolidation report.

To resume:

1. **`apps/lambda-import` does not compile.** `src/lib.rs` declares `mod config`, but `config.rs` was never
   written. Write it.
2. **`apps/lambda-comments` is a stub.** Only `lib.rs` exposing `event` exists. The runtime loop, config and
   handler still need to be written.
3. **Run the full checks, which were not run after the consolidation:** `cargo test --workspace` and the
   xtask layers check (xtask needs network to build).
4. **Land `lambda-port` on `main`** through PR #16 once those pass.
5. **Notes from the phases** are in `tmp/` (`dof.md`, `dof-p11-search.md`, `progress1.md`).

Ferropress is an independent project. It is not affiliated with, sponsored by, or endorsed by WordPress,
the WordPress Foundation or Automattic. "WordPress" is a trademark of the WordPress Foundation and is used
here only to describe compatibility.

## How it works

- **Native core:** users, content, queries, hooks, REST, cron, multisite and the rest of WordPress's
  server-side behavior are implemented in Rust.
- **PHP engine in Rust:** plugin and theme PHP files are inputs to a Rust-implemented PHP engine; no Zend
  Engine, PHP-FPM or `php` binary is used in production.
- **Compatibility bridge:** plugins see the WordPress functions, classes, hooks and globals they expect,
  backed by the native Rust implementation.
- **Own admin, full plugin admin support:** Ferropress has its own admin application that hosts everything
  plugins and themes add to the admin.
- **Proven by tests:** every behavior is compared against a reference WordPress installation, and plugin
  and theme compatibility is published per certified version.

Ferropress does not copy WordPress code. Behavior is studied, specified in our own words, and implemented
independently; see the [clean implementation policy](.cursor/rules/clean-room-copyright.mdc).

## Documentation

- [AGENTS.md](AGENTS.md) — engineering rules for contributors and coding agents
- [CONTRIBUTING.md](CONTRIBUTING.md) — how to contribute
- [SECURITY.md](SECURITY.md) — reporting vulnerabilities

## Requirements

- Rust (pinned in `rust-toolchain.toml` once the workspace is created)
- Docker, for the reference lab used by differential tests

## License

Ferropress is free software, licensed under the GNU General Public License, version 2 or (at your option)
any later version (`GPL-2.0-or-later`). See [LICENSE](LICENSE).
