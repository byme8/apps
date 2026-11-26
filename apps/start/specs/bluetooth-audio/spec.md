# Bluetooth audio devices

## Goal

Pair AirPods once in Windows Settings. Then press Alt+Space, type "airp", and a row "AirPods Pro" with
the tag "Bluetooth" and the word "Connect" on its right comes first. Press Enter and the AirPods connect
and become the playback device, with no Settings page or flyout. The next time you show Start, the row
says "Disconnect", and Enter disconnects them. Typing "bluetooth" lists every paired audio device.

## Current state

- Results come from `Launcher::refresh` (`src/launcher_results.rs`): ranked items (user commands and
  `self.apps`) plus the built-in entries `Entry::Path`, `Env`, `Settings` and `Create`. A built-in entry
  matches by a fixed list of names (`ENV_NAMES` etc.) and is inserted among the items by its `Score`.
- Labels, tags and icons for each entry are in `src/launcher_list.rs` (`tag`, `label`, the icon match).
- `Target` (`src/item.rs`) is serialized into `commands.json`, so it holds only what a user can save.
- Launching runs on its own thread with COM initialized and sends back an `Outcome`
  (`src/launch.rs`). A failed launch shows its error the next time Start is shown.
- Status rows run on each showing and stop when Start hides (`src/launcher_status.rs`). This is the
  model for refreshing device state once per showing.
- Windows deps: `windows` 0.62 has no `Win32_Media_Audio` or `Win32_Media_KernelStreaming` features yet.
- Nothing about Bluetooth or audio exists in Start.

## Approach

Use the established way to connect a paired Bluetooth audio device without the Settings UI, the one
ToothTray and AudioPlaybackConnector use. For each audio endpoint that belongs to a Bluetooth device,
walk its device topology to the KS filter. Then send `KSPROPSETID_BtAudio` /
`KSPROPERTY_ONESHOT_RECONNECT` (to connect) or `KSPROPERTY_ONESHOT_DISCONNECT` (to disconnect) through
`IKsControl::KsProperty`. Windows then reconnects the device's A2DP and HFP profiles itself. The
alternative, `BluetoothSetServiceState` (turning the audio service off and back on), was rejected: it
reinstalls drivers, takes seconds, and needs admin rights on some machines.

- Enumeration: `IMMDeviceEnumerator::EnumAudioEndpoints(eAll, ACTIVE | UNPLUGGED)`. A disconnected
  Bluetooth endpoint reports UNPLUGGED. Keep endpoints whose KS filter answers the BtAudio property set,
  or whose enumerator is `BTHENUM`/`BTHHFENUM` (settled by trying). Topology path: `IDeviceTopology` →
  connector 0 → `GetConnectedTo` → `IPart::GetTopologyObject` → `GetDeviceId` → that device's
  `IMMDevice::Activate::<IKsControl>`.
- One row per physical device, not per endpoint: AirPods expose a stereo endpoint and a hands-free one.
  Group them by `PKEY_Device_ContainerId`. Show the device's friendly name. The device counts as
  connected if any of its endpoints is ACTIVE. Connect and disconnect are sent to every endpoint's
  filter, and the first success counts (assumed).
- New module `src/bt_audio.rs` (Windows) and `src/bt_audio_mac.rs` (macOS: IOBluetooth `pairedDevices`
  of the audio major class, `openConnection` / `closeConnection`, user). Its
  `list()` runs on a thread when Start shows, like the status rows, so the hotkey stays instant. Its
  `toggle(device)` runs on the launch thread and returns an `Outcome`, so errors show the way failed
  launches do.
- A new `Entry::Audio(Device)`, not a new `Target`. Devices are discovered, not saved, so
  `commands.json` keeps its format (assumed). The entry matches on the device name, plus "bluetooth"
  as an extra name ("connect" was dropped: it flooded queries such as "con" for Console). The worker
  re-reads the connected state before toggling, so a stale row never sends the wrong verb. Rows that are not ranked get no frecency boost in this version
  (assumed).
- Row: tag "Bluetooth" and a headphones glyph (use the one in the kit if it has one, otherwise add it to
  the kit). The right side says "Connect" or "Disconnect" (assumed). The state is read once per
  showing and is not watched live.
- Add the `windows` features `Win32_Media_Audio`, `Win32_Media_KernelStreaming` and
  `Win32_Devices_Properties` (or whatever 0.62 calls them, settled by trying).
- Only the friendly-name row is specced. Whether Windows 11 also makes the device the default output
  is settled by trying; if it doesn't, setting the default through the undocumented `IPolicyConfig` is
  a separate item.
- Limit: the dev machine is macOS, so the Windows path has never been compiled; its demo needs a Windows
  machine with paired Bluetooth headphones.
- Unknown: whether AirPods out of the case but asleep answer ONESHOT_RECONNECT. ToothTray reports that
  they do once they have been paired with this PC.
- Updates `specs/launcher/spec.md` Current state when it is kept (RULE-specs).
