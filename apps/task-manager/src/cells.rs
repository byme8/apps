use gpui::SharedString;
use ui_kit_gpui::table::Cell;

use crate::format::{self, Value};
use crate::model::Model;
use crate::theme::layout;
use crate::tree::Column;

pub fn width(column: Column) -> Option<f32> {
    match column {
        Column::Name => None,
        Column::Pid => Some(layout::PID_WIDTH),
        Column::Started => Some(layout::STARTED_WIDTH),
        Column::Cpu => Some(layout::CPU_WIDTH),
        Column::Memory => Some(layout::MEMORY_WIDTH),
        Column::Disk => Some(layout::DISK_WIDTH),
        Column::Gpu => Some(layout::GPU_WIDTH),
        Column::GpuMemory => Some(layout::GPU_MEMORY_WIDTH),
        Column::Network => Some(layout::NETWORK_WIDTH),
    }
}

pub fn unit_slot(column: Column) -> Option<f32> {
    match column {
        Column::Pid => Some(layout::PID_UNIT_SLOT),
        Column::Started => Some(layout::STARTED_UNIT_SLOT),
        Column::Disk => Some(layout::DISK_UNIT_SLOT),
        Column::Network => Some(layout::NETWORK_UNIT_SLOT),
        Column::Name | Column::Cpu | Column::Memory | Column::Gpu | Column::GpuMemory => None,
    }
}

pub fn cell(v: Value, column: Column) -> Cell {
    Cell {
        number: v.number,
        unit: v.unit.into(),
        color: v.color,
        width: width(column).unwrap_or_default(),
        unit_slot: unit_slot(column),
        tooltip: None,
    }
}

pub fn total(column: Column, model: &Model) -> SharedString {
    let t = &model.totals;
    match column {
        Column::Name => format::count(model.tree.nodes.len()).into(),
        Column::Pid | Column::Started => SharedString::default(),
        Column::Cpu => format::cpu_total(t.cpu).into(),
        Column::Memory => format::memory_share(t.memory_used, t.memory_total).into(),
        Column::Disk => format::disk_total(t.disk).into(),
        Column::Gpu => format::gpu_total(t.gpu).into(),
        Column::GpuMemory => format::gpu_memory_total(t.gpu_memory).into(),
        Column::Network => format::network_total(t.network).into(),
    }
}
