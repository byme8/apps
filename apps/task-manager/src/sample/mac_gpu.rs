#[derive(Clone, Debug)]
pub struct GpuProcessMemory {
    pub pid: u32,
    pub luid: u64,
    pub dedicated: u64,
    pub shared: u64,
}
