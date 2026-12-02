//! Opt-in forensic texture audit logger (`VICTORY_TEX_AUDIT=1`).
//!
//! Zero cost when disabled: every hook checks a cached `OnceLock<bool>` before
//! inspecting views or resources. When enabled, events are rate-limited per
//! kind (first 150 events + every 200th afterwards) so logs stay bounded and
//! frame pacing is unaffected.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::descriptor::View;
use crate::object::This;

const BURST: u64 = 150;
const STRIDE: u64 = 200;

#[repr(usize)]
#[derive(Clone, Copy)]
enum Kind {
    BlankZeros = 0,
    BlankFilled = 1,
    PartlyMapped = 2,
    SilentChange = 3,
    NullOrNeutralSlot = 4,
    SmallFirstReborn = 5,
    BlankHeldNeutral = 6,
}

static COUNTS: [AtomicU64; 7] = [const { AtomicU64::new(0) }; 7];

/// Whether `VICTORY_TEX_AUDIT=1` is enabled.
#[inline]
pub(crate) fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| crate::switch::on("VICTORY_TEX_AUDIT"))
}

#[inline]
fn take(kind: Kind) -> Option<u64> {
    if !enabled() {
        return None;
    }
    let n = COUNTS[kind as usize].fetch_add(1, Ordering::Relaxed) + 1;
    (n <= BURST || n.is_multiple_of(STRIDE)).then_some(n)
}

#[derive(Clone, Copy, Default)]
pub(crate) struct TexMeta {
    pub addr: u64,
    pub width: u64,
    pub height: u32,
    pub mips: u16,
    pub format: u32,
}

impl TexMeta {
    pub(crate) fn from_resource(this: This, fallback_addr: u64) -> Self {
        match crate::resource::audit_info(this) {
            Some((addr, width, height, mips, format)) => Self {
                addr: if addr != 0 { addr } else { fallback_addr },
                width,
                height,
                mips,
                format,
            },
            None => Self {
                addr: fallback_addr,
                ..Self::default()
            },
        }
    }

    pub(crate) fn from_placed(addr: u64, resource: &[u32; 14]) -> Self {
        let (width, height, mips, format) = crate::resource::placed_audit_info(resource);
        Self {
            addr,
            width,
            height,
            mips,
            format,
        }
    }

    pub(crate) fn from_view(view: &View, fallback_addr: u64) -> Self {
        match view {
            View::Placed(_, resource, desc) => {
                let addr = u64::from(desc[10]) | (u64::from(desc[11]) << 32);
                Self::from_placed(if addr != 0 { addr } else { fallback_addr }, resource)
            }
            View::Shader(r, _) | View::Unordered(r, _, _) => {
                Self::from_resource(*r as This, fallback_addr)
            }
            _ => Self {
                addr: fallback_addr,
                ..Self::default()
            },
        }
    }
}

pub(crate) fn blank_zeros(frame: u64, slot: u32, meta: TexMeta, first_level: u32, bytes: u64) {
    let Some(seq) = take(Kind::BlankZeros) else {
        return;
    };
    tracing::info!(
        target: "tex_audit",
        kind = "blank_zeros",
        seq,
        frame,
        slot,
        addr = %format_args!("{:#x}", meta.addr),
        width = meta.width,
        height = meta.height,
        mips = meta.mips,
        format = meta.format,
        first_level,
        bytes,
    );
}

pub(crate) fn blank_filled(frame: u64, slot: u32, meta: TexMeta, waited_frames: u64) {
    let Some(seq) = take(Kind::BlankFilled) else {
        return;
    };
    tracing::info!(
        target: "tex_audit",
        kind = "blank_filled",
        seq,
        frame,
        slot,
        addr = %format_args!("{:#x}", meta.addr),
        width = meta.width,
        height = meta.height,
        format = meta.format,
        waited_frames,
    );
}

pub(crate) fn partly_mapped(frame: u64, slot: u32, meta: TexMeta, missing_first_page: bool) {
    let Some(seq) = take(Kind::PartlyMapped) else {
        return;
    };
    tracing::info!(
        target: "tex_audit",
        kind = "partly_mapped",
        seq,
        frame,
        slot,
        addr = %format_args!("{:#x}", meta.addr),
        width = meta.width,
        height = meta.height,
        mips = meta.mips,
        format = meta.format,
        missing_first_page,
    );
}

pub(crate) fn silent_change(frame: u64, slot: u32, meta: TexMeta) {
    let Some(seq) = take(Kind::SilentChange) else {
        return;
    };
    tracing::info!(
        target: "tex_audit",
        kind = "silent_change",
        seq,
        frame,
        slot,
        addr = %format_args!("{:#x}", meta.addr),
        width = meta.width,
        height = meta.height,
        format = meta.format,
    );
}

pub(crate) fn null_or_neutral_slot(frame: u64, slot: u32, reason: &'static str, meta: TexMeta) {
    let Some(seq) = take(Kind::NullOrNeutralSlot) else {
        return;
    };
    tracing::info!(
        target: "tex_audit",
        kind = "null_or_neutral_slot",
        seq,
        frame,
        slot,
        reason,
        addr = %format_args!("{:#x}", meta.addr),
        width = meta.width,
        height = meta.height,
        format = meta.format,
    );
}

pub(crate) fn small_first_reborn(
    frame: u64,
    action: &'static str,
    meta: TexMeta,
    first_level: u32,
) {
    let Some(seq) = take(Kind::SmallFirstReborn) else {
        return;
    };
    tracing::info!(
        target: "tex_audit",
        kind = "small_first_reborn",
        seq,
        frame,
        action,
        addr = %format_args!("{:#x}", meta.addr),
        width = meta.width,
        height = meta.height,
        mips = meta.mips,
        first_level,
        format = meta.format,
    );
}

pub(crate) fn blank_held_neutral(
    frame: u64,
    slot: u32,
    meta: TexMeta,
    first_level: u32,
    bytes: u64,
    reason: &'static str,
) {
    let Some(seq) = take(Kind::BlankHeldNeutral) else {
        return;
    };
    tracing::info!(
        target: "tex_audit",
        kind = "blank_held_neutral",
        seq,
        frame,
        slot,
        reason,
        addr = %format_args!("{:#x}", meta.addr),
        width = meta.width,
        height = meta.height,
        mips = meta.mips,
        format = meta.format,
        first_level,
        bytes,
    );
}
