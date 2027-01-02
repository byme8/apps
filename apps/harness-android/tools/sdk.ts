import { existsSync, statSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";

import { TARGET_DIR, rootOf } from "../../../tools/app-config";

const RUST = "1.100.1";
const RUST_HOST = "aarch64-apple-darwin";
const NDK = "28.2.13676358";
const NDK_NAME = "android-ndk-r28c";
const PLATFORM = "android-37.0";
const BUILD_TOOLS = "36.0.0";
const JDK = "21";
const OLDEST_API = "31";
const SMALLEST_CLANG = 1_000_000;

export const RUST_TARGET = "aarch64-linux-android";
export const ABI = "arm64-v8a";
export const APP_ROOT = rootOf(import.meta.url);
export const ANDROID_TARGET_DIR = join(TARGET_DIR, "android");

const SDK_DIR = join(homedir(), "Library", "Android", "sdk");
const TOOLCHAIN = join(homedir(), ".rustup", "toolchains", `${RUST}-${RUST_HOST}`);
const NDK_BIN = join(SDK_DIR, "ndk", NDK, "toolchains/llvm/prebuilt/darwin-x86_64/bin");
const NDK_URL = `https://dl.google.com/android/repository/${NDK_NAME}-darwin.zip`;

export const CARGO = join(TOOLCHAIN, "bin", "cargo");
export const STRIP = join(NDK_BIN, "llvm-strip");
export const ADB = join(SDK_DIR, "platform-tools", "adb");

type Need = { name: string; found: () => boolean; install: string };

const rustInstall = [
  "curl -fsSo /tmp/rustup-init",
  `https://static.rust-lang.org/rustup/dist/${RUST_HOST}/rustup-init &&`,
  "chmod +x /tmp/rustup-init &&",
  "RUSTUP_HOME=~/.rustup CARGO_HOME=~/.rustup/cargo RUSTUP_INIT_SKIP_PATH_CHECK=yes",
  "/tmp/rustup-init -y --no-modify-path --profile minimal",
  `--default-toolchain ${RUST} --target ${RUST_TARGET} &&`,
  "RUSTUP_HOME=~/.rustup CARGO_HOME=~/.rustup/cargo",
  "~/.rustup/cargo/bin/rustup set auto-install disable",
].join(" ");

const ndkInstall = [
  `curl -fo /tmp/ndk.zip ${NDK_URL} &&`,
  `unzip -q /tmp/ndk.zip -d ${SDK_DIR}/ndk &&`,
  `mv ${SDK_DIR}/ndk/${NDK_NAME} ${SDK_DIR}/ndk/${NDK}`,
].join(" ");

function javaHome(): string | undefined {
  const result = Bun.spawnSync(["/usr/libexec/java_home", "-F", "-v", JDK]);

  return result.exitCode === 0 ? result.stdout.toString().trim() : undefined;
}

function isProgram(path: string): boolean {
  return existsSync(path) && statSync(path).size > SMALLEST_CLANG;
}

function sdkInstall(name: string): string {
  return `${SDK_DIR}/cmdline-tools/latest/bin/android sdk install ${name}`;
}

const needs: Need[] = [
  {
    name: `Rust ${RUST} with the target ${RUST_TARGET}`,
    found: () => existsSync(CARGO) && existsSync(join(TOOLCHAIN, "lib/rustlib", RUST_TARGET)),
    install: rustInstall,
  },
  {
    name: `the Android NDK ${NDK}, unpacked with its links`,
    found: () => isProgram(join(NDK_BIN, "clang")),
    install: ndkInstall,
  },
  {
    name: `the Android platform ${PLATFORM}`,
    found: () => existsSync(join(SDK_DIR, "platforms", PLATFORM)),
    install: sdkInstall(`platforms/${PLATFORM}`),
  },
  {
    name: `the Android build-tools ${BUILD_TOOLS}`,
    found: () => existsSync(join(SDK_DIR, "build-tools", BUILD_TOOLS)),
    install: sdkInstall(`build-tools/${BUILD_TOOLS}`),
  },
  {
    name: `JDK ${JDK}`,
    found: () => javaHome() !== undefined,
    install: `brew install --cask microsoft-openjdk@${JDK}`,
  },
];

export function missing(): string[] {
  return needs
    .filter((need) => !need.found())
    .map((need) => `missing: ${need.name}\n  install it with:\n  ${need.install}`);
}

export function androidEnv(): Record<string, string | undefined> {
  return {
    ...process.env,
    ANDROID_HOME: SDK_DIR,
    ANDROID_SDK_ROOT: SDK_DIR,
    JAVA_HOME: javaHome(),
  };
}

export function rustEnv(): Record<string, string | undefined> {
  const clang = join(NDK_BIN, `${RUST_TARGET}${OLDEST_API}-clang`);

  return {
    ...androidEnv(),
    RUSTC: join(TOOLCHAIN, "bin", "rustc"),
    RUSTDOC: join(TOOLCHAIN, "bin", "rustdoc"),
    CARGO_TARGET_DIR: ANDROID_TARGET_DIR,
    CARGO_PROFILE_RELEASE_STRIP: "none",
    CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER: clang,
    CC_aarch64_linux_android: clang,
    CXX_aarch64_linux_android: `${clang}++`,
    AR_aarch64_linux_android: join(NDK_BIN, "llvm-ar"),
  };
}
