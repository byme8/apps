import { dlopen, FFIType, JSCallback, ptr, read } from "bun:ffi";
import type { Backend, Device } from "./device";

const INPUT_CODE = 0x60;
const PHYSICAL_MONITOR_SIZE = 8 + 128 * 2;

const user32 = dlopen("user32.dll", {
  EnumDisplayMonitors: {
    args: [FFIType.ptr, FFIType.ptr, FFIType.function, FFIType.ptr],
    returns: FFIType.i32,
  },
});

const dxva2 = dlopen("dxva2.dll", {
  GetNumberOfPhysicalMonitorsFromHMONITOR: { args: [FFIType.ptr, FFIType.ptr], returns: FFIType.i32 },
  GetPhysicalMonitorsFromHMONITOR: { args: [FFIType.ptr, FFIType.u32, FFIType.ptr], returns: FFIType.i32 },
  DestroyPhysicalMonitors: { args: [FFIType.u32, FFIType.ptr], returns: FFIType.i32 },
  GetVCPFeatureAndVCPFeatureReply: {
    args: [FFIType.ptr, FFIType.u8, FFIType.ptr, FFIType.ptr, FFIType.ptr],
    returns: FFIType.i32,
  },
  SetVCPFeature: { args: [FFIType.ptr, FFIType.u8, FFIType.u32], returns: FFIType.i32 },
  GetCapabilitiesStringLength: { args: [FFIType.ptr, FFIType.ptr], returns: FFIType.i32 },
  CapabilitiesRequestAndCapabilitiesReply: {
    args: [FFIType.ptr, FFIType.ptr, FFIType.u32],
    returns: FFIType.i32,
  },
});

const api = dxva2.symbols;

function displayMonitors(): number[] {
  const found: number[] = [];
  const callback = new JSCallback(
    (hMonitor: number) => {
      found.push(hMonitor);
      return 1;
    },
    { args: [FFIType.ptr, FFIType.ptr, FFIType.ptr, FFIType.ptr], returns: FFIType.i32 },
  );
  user32.symbols.EnumDisplayMonitors(null, null, callback.ptr, null);
  callback.close();
  return found;
}

function device(handle: number, name: string): Device {
  return {
    name,
    async read() {
      const current = new Uint32Array(1);
      const max = new Uint32Array(1);
      const ok = api.GetVCPFeatureAndVCPFeatureReply(handle, INPUT_CODE, null, ptr(current), ptr(max));
      return ok ? current[0] & 0xff : undefined;
    },
    async supported() {
      const len = new Uint32Array(1);
      if (!api.GetCapabilitiesStringLength(handle, ptr(len)) || len[0] === 0) return undefined;
      const buf = new Uint8Array(len[0]);
      if (!api.CapabilitiesRequestAndCapabilitiesReply(handle, ptr(buf), len[0])) return undefined;
      const caps = new TextDecoder().decode(buf).replace(/\0.*$/, "");
      return caps.match(/60\s*\(([^)]*)\)/i)?.[1]?.trim();
    },
    async write(value: number) {
      return Boolean(api.SetVCPFeature(handle, INPUT_CODE, value));
    },
  };
}

export const windows: Backend = async (visit) => {
  const devices: Device[] = [];
  const buffers: { count: number; buf: Uint8Array }[] = [];
  for (const hMonitor of displayMonitors()) {
    const count = new Uint32Array(1);
    if (!api.GetNumberOfPhysicalMonitorsFromHMONITOR(hMonitor, ptr(count)) || count[0] === 0) continue;
    const buf = new Uint8Array(PHYSICAL_MONITOR_SIZE * count[0]);
    if (!api.GetPhysicalMonitorsFromHMONITOR(hMonitor, count[0], ptr(buf))) continue;
    buffers.push({ count: count[0], buf });
    for (let i = 0; i < count[0]; i++) {
      const base = i * PHYSICAL_MONITOR_SIZE;
      const chars = new Uint16Array(buf.buffer, base + 8, 128);
      const end = chars.indexOf(0);
      const name = String.fromCharCode(...chars.subarray(0, end < 0 ? 128 : end));
      devices.push(device(Number(read.u64(ptr(buf), base)), name));
    }
  }
  try {
    await visit(devices);
  } finally {
    for (const { count, buf } of buffers) api.DestroyPhysicalMonitors(count, ptr(buf));
  }
};
