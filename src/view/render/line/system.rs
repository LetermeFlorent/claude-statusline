use super::Out;
use crate::config::Metric;
use crate::messages;
use crate::num;
use crate::render::text::{decimal, pct_text, whole, PERCENT_SCALE};
use crate::render::SysValue;
use alloc::format;
use alloc::string::String;

pub(in crate::view::render) const GIB: f64 = 1_073_741_824.0;
const MIB: f64 = 1_048_576.0;

pub(in crate::view::render) fn used_memory(used: f64, total: f64) -> String {
    let text = memory(used);
    match text.strip_suffix('G') {
        Some(number) if total >= GIB => String::from(number),
        _ => text,
    }
}

pub(in crate::view::render) fn memory(bytes: f64) -> String {
    if bytes < GIB {
        format!("{}M", num::round(bytes / MIB) as u64)
    } else {
        format!("{}G", decimal(bytes / GIB))
    }
}

impl Out<'_> {
    pub(super) fn system(&mut self, reading: &SysValue) {
        let cfg = self.cfg;
        let (name, palette, pct, text) = match reading.metric {
            Metric::Ram => {
                let pct = reading
                    .ram
                    .filter(|(total, _)| *total > 0.0)
                    .map(|(total, available)| (total - available) / total * PERCENT_SCALE);
                let text = match (pct, reading.ram) {
                    (Some(_), Some((total, available))) => messages::RAM_USAGE
                        .with(&[&used_memory(total - available, total), &memory(total)]),
                    _ => pct_text(None),
                };
                (String::from("ram"), cfg.pal_ram, pct, text)
            }
            Metric::Io => (
                cfg.disk_label(),
                cfg.pal_dsk,
                reading.pct,
                pct_text(reading.pct),
            ),
            Metric::Cpu => (
                String::from("cpu"),
                cfg.pal_cpu,
                reading.pct,
                pct_text(reading.pct),
            ),
        };
        self.label(&name);
        self.line.push(' ');
        let color = match pct {
            Some(p) if whole(p) > cfg.sys_hot => palette.hot,
            Some(p) if whole(p) > cfg.sys_warn => palette.warn,
            _ => palette.ok,
        };
        let last = self.bar(pct, color);
        self.line.push(' ');
        self.value(&text, pct, last);
    }
}
