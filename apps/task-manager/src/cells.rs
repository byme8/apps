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
        Column::Cpu | Column::Gpu => Some(layout::PERCENT_UNIT_SLOT),
        Column::Name | Column::Memory | Column::GpuMemory => None,
    }
}

pub fn shown_unit_slot(column: Column, model: &Model) -> Option<f32> {
    let t = &model.totals;
    let blank = match column {
        Column::Gpu => t.gpu.is_none(),
        Column::GpuMemory => t.gpu_memory.is_none(),
        Column::Network => t.network.is_none(),
        _ => false,
    };
    if blank { Some(0.0) } else { unit_slot(column) }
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
        Column::Name | Column::Pid | Column::Started => SharedString::default(),
        Column::Cpu => format::cpu_total(t.cpu).into(),
        Column::Memory => format::memory_share(t.memory_used, t.memory_total).into(),
        Column::Disk => format::disk_total(t.disk).into(),
        Column::Gpu => format::gpu_total(t.gpu).into(),
        Column::GpuMemory => format::gpu_memory_total(t.gpu_memory).into(),
        Column::Network => format::network_total(t.network).into(),
    }
}
