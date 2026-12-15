use windows::Win32::System::Performance::{
    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE,
    PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE, PDH_HCOUNTER, PDH_HQUERY, PDH_MORE_DATA,
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhGetFormattedCounterValue, PdhOpenQueryW,
};
use windows::core::PCWSTR;

const SUCCESS: u32 = 0;
const READ_ATTEMPTS: usize = 3;

pub struct Query {
    query: PDH_HQUERY,
    counters: Vec<Option<PDH_HCOUNTER>>,
    items: Vec<u64>,
}

// SAFETY: the PDH handles are only used through `&mut Query`, so by one thread at a time.
unsafe impl Send for Query {}

impl Drop for Query {
    fn drop(&mut self) {
        // SAFETY: the query came from PdhOpenQueryW and is closed once, here.
        unsafe { PdhCloseQuery(self.query) };
    }
}

fn valid(status: u32) -> bool {
    status == PDH_CSTATUS_VALID_DATA || status == PDH_CSTATUS_NEW_DATA
}

impl Query {
    pub fn open(paths: &[PCWSTR]) -> Option<Query> {
        let mut query = PDH_HQUERY::default();
        // SAFETY: `query` is a valid out-pointer.
        if unsafe { PdhOpenQueryW(PCWSTR::null(), 0, &mut query) } != SUCCESS {
            return None;
        }
        let mut out = Query {
            query,
            counters: Vec::with_capacity(paths.len()),
            items: Vec::new(),
        };
        for &path in paths {
            let mut counter = PDH_HCOUNTER::default();
            // SAFETY: the query is open and `counter` is a valid out-pointer.
            let added = unsafe { PdhAddEnglishCounterW(out.query, path, 0, &mut counter) };
            out.counters.push((added == SUCCESS).then_some(counter));
        }
        out.collect();
        Some(out)
    }

    pub fn collect(&mut self) -> bool {
        // SAFETY: the query is open.
        unsafe { PdhCollectQueryData(self.query) == SUCCESS }
    }

    pub fn value(&self, index: usize) -> Option<f64> {
        let counter = (*self.counters.get(index)?)?;
        let mut value = PDH_FMT_COUNTERVALUE::default();
        // SAFETY: the counter belongs to this open query and `value` is a valid out-pointer.
        let status =
            unsafe { PdhGetFormattedCounterValue(counter, PDH_FMT_DOUBLE, None, &mut value) };
        if status != SUCCESS || !valid(value.CStatus) {
            return None;
        }
        // SAFETY: PDH_FMT_DOUBLE was requested, so the union holds a double.
        Some(unsafe { value.Anonymous.doubleValue })
    }

    pub fn array(&mut self, index: usize) -> Vec<(String, f64)> {
        let Some(Some(counter)) = self.counters.get(index).copied() else {
            return Vec::new();
        };
        for _ in 0..READ_ATTEMPTS {
            let mut bytes = (self.items.len() * 8) as u32;
            let mut count = 0u32;
            let buffer = (bytes > 0).then(|| self.items.as_mut_ptr().cast());
            // SAFETY: `items` is writable for `bytes` bytes; with no buffer PDH only reports the size.
            let status = unsafe {
                PdhGetFormattedCounterArrayW(
                    counter,
                    PDH_FMT_DOUBLE,
                    &mut bytes,
                    &mut count,
                    buffer,
                )
            };
            if status == PDH_MORE_DATA {
                self.items.resize((bytes as usize).div_ceil(8), 0);
                continue;
            }
            if status != SUCCESS {
                return Vec::new();
            }
            let base = self.items.as_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            return (0..count as usize)
                .filter_map(|i| {
                    // SAFETY: PDH wrote `count` items at the start of the 8-byte aligned buffer.
                    let item = unsafe { &*base.add(i) };
                    if !valid(item.FmtValue.CStatus) {
                        return None;
                    }
                    // SAFETY: PDH_FMT_DOUBLE was requested, so the union holds a double.
                    let value = unsafe { item.FmtValue.Anonymous.doubleValue };
                    // SAFETY: the name is a NUL-terminated string inside the same buffer.
                    let name = unsafe { item.szName.to_string() }.ok()?;
                    Some((name, value))
                })
                .collect();
        }
        Vec::new()
    }
}
