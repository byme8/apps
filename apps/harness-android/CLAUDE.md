# Harness for Android

The phone client of Harness: native Jetpack Compose on Compose foundation, without Material. What is not drawn is Rust: `crates/harness-remote-ffi` gives it to Kotlin through UniFFI.

- RULE-build-check: Run `bun tools/build-check.ts` once when a feature is complete and include its output in the report; during work, only build (`bun tools/dev.ts build`).
- RULE-line-limit: No source file over 256 lines, and at most 16 source files directly in one folder; build-check enforces both.
- RULE-dev-commands: Every dev command goes through `bun tools/dev.ts build|test|run|install|stop`. Versions and paths of the SDK, the NDK and Rust are in `tools/sdk.ts`; `app/build.gradle.kts` repeats those that Gradle needs.
- RULE-own-toolchain: Rust for Android is called by its full path in `~/.rustup/toolchains` and builds into `target/android`. rustup's own `cargo` is never called: it obeys `rust-toolchain.toml` and would fetch another Rust.
- RULE-devices: Only `tools/job.ts` calls `device.ts` of the skill `mobile-developer`, which picks, boots, locks and stops devices. Build first, then submit; a job never builds.
- RULE-real-home: Gradle and `device.ts` run with the user's own HOME and TMPDIR. Only a Harness that is started for a check gets temporary ones.
- RULE-users-app: `os.a.harness` is the app the user works with, `os.a.harness.debug` is for checks. Nothing is installed on a phone before the user is told.
- RULE-generated: `app/build/rust/` holds the Kotlin bindings and the library. Change the Rust crate, never these files.
- RULE-close: An object from Rust is closed by the one who made it. Traits that Kotlin implements are foreign traits, not callback interfaces.
