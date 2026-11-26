use std::collections::BTreeMap;

use windows::Win32::Devices::FunctionDiscovery::{
    PKEY_Device_ContainerId, PKEY_DeviceInterface_FriendlyName,
};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::{
    DEVICE_STATE, DEVICE_STATE_ACTIVE, DEVICE_STATE_UNPLUGGED, IDeviceTopology, IMMDevice,
    IMMDeviceEnumerator, IPart, MMDeviceEnumerator, eAll,
};
use windows::Win32::Media::KernelStreaming::{
    IKsControl, KSIDENTIFIER, KSIDENTIFIER_0, KSIDENTIFIER_0_0, KSPROPERTY_BTAUDIO,
    KSPROPERTY_ONESHOT_DISCONNECT, KSPROPERTY_ONESHOT_RECONNECT, KSPROPERTY_TYPE_GET,
    KSPROPSETID_BtAudio,
};
use windows::Win32::System::Com::StructuredStorage::{PropVariantClear, PropVariantToStringAlloc};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
    CoUninitialize, STGM_READ,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::core::{HSTRING, Interface, PWSTR, Result};

use crate::item::AudioDevice;
use crate::launch::Outcome;

pub fn list() -> flume::Receiver<Vec<AudioDevice>> {
    let (tx, rx) = flume::bounded(1);
    std::thread::Builder::new()
        .name("bt-audio-list".into())
        .spawn(move || tx.send(with_com(scan).unwrap_or_default()).ok())
        .ok();
    rx
}

pub fn toggle(device: &AudioDevice) -> flume::Receiver<Outcome> {
    let device = device.clone();
    let (tx, rx) = flume::bounded(1);
    let failed = tx.clone();
    let spawned = std::thread::Builder::new()
        .name("bt-audio-toggle".into())
        .spawn(move || {
            tx.send(with_com(|| switch(&device)).unwrap_or_else(failure))
                .ok()
        });
    if let Err(e) = spawned {
        failed.send(Outcome::Failed(e.to_string())).ok();
    }
    rx
}

fn failure(e: windows::core::Error) -> Outcome {
    Outcome::Failed(e.message())
}

fn with_com<T>(f: impl FnOnce() -> Result<T>) -> Result<T> {
    // SAFETY: called only on a thread this module spawned and owns for the whole call.
    let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let result = f();
    if com.is_ok() {
        // SAFETY: pairs with the successful CoInitializeEx above; every COM object made in `f` is dropped.
        unsafe { CoUninitialize() };
    }
    result
}

fn enumerator() -> Result<IMMDeviceEnumerator> {
    // SAFETY: COM is initialised on this thread by `with_com`.
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }
}

fn take(text: PWSTR) -> String {
    // SAFETY: `text` is a NUL-terminated string the callee allocated with CoTaskMemAlloc.
    let owned = unsafe { text.to_string() }.unwrap_or_default();
    // SAFETY: the string is freed once, after it was copied.
    unsafe { CoTaskMemFree(Some(text.0 as _)) };
    owned
}

fn property(store: &IPropertyStore, key: &PROPERTYKEY) -> Option<String> {
    // SAFETY: `key` points to a valid PROPERTYKEY for the duration of the call.
    let mut value = unsafe { store.GetValue(key) }.ok()?;
    // SAFETY: `value` is an initialised PROPVARIANT returned by GetValue.
    let text = unsafe { PropVariantToStringAlloc(&value) }.ok().map(take);
    // SAFETY: `value` is owned here and cleared exactly once.
    unsafe { PropVariantClear(&mut value) }.ok();
    text.filter(|t| !t.is_empty())
}

fn filter_id(endpoint: &IMMDevice) -> Result<String> {
    // SAFETY: COM calls on live interfaces; each result is checked before use.
    unsafe {
        let topology: IDeviceTopology = endpoint.Activate(CLSCTX_ALL, None)?;
        let part: IPart = topology.GetConnector(0)?.GetConnectedTo()?.cast()?;
        Ok(take(part.GetTopologyObject()?.GetDeviceId()?))
    }
}

fn is_bluetooth(filter: &str) -> bool {
    let filter = filter.to_ascii_lowercase();
    filter.contains("bthenum") || filter.contains("bthhfenum")
}

fn scan() -> Result<Vec<AudioDevice>> {
    let enumerator = enumerator()?;
    let wanted = DEVICE_STATE(DEVICE_STATE_ACTIVE.0 | DEVICE_STATE_UNPLUGGED.0);
    // SAFETY: COM is initialised on this thread; the enumerator is live.
    let endpoints = unsafe { enumerator.EnumAudioEndpoints(eAll, wanted) }?;
    let mut devices: BTreeMap<String, AudioDevice> = BTreeMap::new();
    // SAFETY: `endpoints` is a live collection.
    let count = unsafe { endpoints.GetCount() }?;
    for index in 0..count {
        // SAFETY: `index` is below the collection's count.
        let Ok(endpoint) = (unsafe { endpoints.Item(index) }) else {
            continue;
        };
        let Some(filter) = filter_id(&endpoint).ok().filter(|f| is_bluetooth(f)) else {
            continue;
        };
        // SAFETY: `endpoint` is a live device.
        let Ok(store) = (unsafe { endpoint.OpenPropertyStore(STGM_READ) }) else {
            continue;
        };
        let Some(name) = property(&store, &PKEY_DeviceInterface_FriendlyName) else {
            continue;
        };
        let key = property(&store, &PKEY_Device_ContainerId).unwrap_or_else(|| name.clone());
        // SAFETY: `endpoint` is a live device.
        let active = unsafe { endpoint.GetState() }.is_ok_and(|s| s == DEVICE_STATE_ACTIVE);
        let device = devices.entry(key).or_insert_with(|| AudioDevice {
            name: name.clone(),
            connected: false,
            ids: Vec::new(),
        });
        if name.len() < device.name.len() {
            device.name = name;
        }
        device.connected |= active;
        if !device.ids.contains(&filter) {
            device.ids.push(filter);
        }
    }
    let mut list: Vec<AudioDevice> = devices.into_values().collect();
    list.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(list)
}

fn send(enumerator: &IMMDeviceEnumerator, filter: &str, id: KSPROPERTY_BTAUDIO) -> Result<()> {
    let property = KSIDENTIFIER {
        Anonymous: KSIDENTIFIER_0 {
            Anonymous: KSIDENTIFIER_0_0 {
                Set: KSPROPSETID_BtAudio,
                Id: id.0 as u32,
                Flags: KSPROPERTY_TYPE_GET,
            },
        },
    };
    let mut returned = 0u32;
    // SAFETY: `property` lives across the call, the property takes no data buffer, and
    // `returned` receives the byte count.
    unsafe {
        let device = enumerator.GetDevice(&HSTRING::from(filter))?;
        let control: IKsControl = device.Activate(CLSCTX_ALL, None)?;
        control.KsProperty(
            &property,
            size_of::<KSIDENTIFIER>() as u32,
            std::ptr::null_mut(),
            0,
            &mut returned,
        )
    }
}

fn switch(device: &AudioDevice) -> Result<Outcome> {
    let enumerator = enumerator()?;
    let connected = scan()?
        .into_iter()
        .find(|d| d.ids.iter().any(|id| device.ids.contains(id)))
        .map_or(device.connected, |d| d.connected);
    let id = if connected {
        KSPROPERTY_ONESHOT_DISCONNECT
    } else {
        KSPROPERTY_ONESHOT_RECONNECT
    };
    let mut outcome = Outcome::Failed("no Bluetooth audio endpoint found".into());
    for filter in &device.ids {
        match send(&enumerator, filter, id) {
            Ok(()) => outcome = Outcome::Opened,
            Err(e) if !matches!(outcome, Outcome::Opened) => outcome = failure(e),
            Err(_) => {}
        }
    }
    Ok(outcome)
}
