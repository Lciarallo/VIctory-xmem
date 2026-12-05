use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(windows)]
use windows::Win32::Graphics::Direct3D12::*;

pub(crate) const COMPUTE: u8 = 1;
pub(crate) const DRAWS: u8 = 2;
pub(crate) const SHADERS: u8 = COMPUTE | DRAWS;
const UNNAMED: u8 = 4;

const GLOBAL: u32 = 0;
const TEXTURE: u32 = 1;
const BUFFER: u32 = 2;
const MOST: u32 = 4096;

// D3D12_BARRIER_SYNC raw bit values (matches DirectX 12 Enhanced Barriers spec).
pub(crate) const SYNC_NONE: u32 = 0x0;
pub(crate) const SYNC_ALL: u32 = 0x1;
pub(crate) const SYNC_DRAW: u32 = 0x2;
pub(crate) const SYNC_INDEX_INPUT: u32 = 0x4;
pub(crate) const SYNC_VERTEX_SHADING: u32 = 0x8;
pub(crate) const SYNC_PIXEL_SHADING: u32 = 0x10;
pub(crate) const SYNC_DEPTH_STENCIL: u32 = 0x20;
pub(crate) const SYNC_RENDER_TARGET: u32 = 0x40;
pub(crate) const SYNC_COMPUTE_SHADING: u32 = 0x80;
pub(crate) const SYNC_COPY: u32 = 0x200;
pub(crate) const SYNC_EXECUTE_INDIRECT: u32 = 0x800;
pub(crate) const SYNC_ALL_SHADING: u32 = 0x1000;
pub(crate) const SYNC_NON_PIXEL_SHADING: u32 = 0x2000;
pub(crate) const SYNC_CLEAR_UAV: u32 = 0x8000;

// D3D12_BARRIER_ACCESS raw bit values.
pub(crate) const ACCESS_COMMON: u32 = 0x0;
pub(crate) const ACCESS_VERTEX_BUFFER: u32 = 0x1;
pub(crate) const ACCESS_CONSTANT_BUFFER: u32 = 0x2;
pub(crate) const ACCESS_INDEX_BUFFER: u32 = 0x4;
pub(crate) const ACCESS_RENDER_TARGET: u32 = 0x8;
pub(crate) const ACCESS_UNORDERED_ACCESS: u32 = 0x10;
pub(crate) const ACCESS_DEPTH_STENCIL_WRITE: u32 = 0x20;
pub(crate) const ACCESS_DEPTH_STENCIL_READ: u32 = 0x40;
pub(crate) const ACCESS_SHADER_RESOURCE: u32 = 0x80;
pub(crate) const ACCESS_INDIRECT_ARGUMENT: u32 = 0x200;
pub(crate) const ACCESS_COPY_DEST: u32 = 0x400;
pub(crate) const ACCESS_COPY_SOURCE: u32 = 0x800;
pub(crate) const ACCESS_RESOLVE_SOURCE: u32 = 0x2000;
pub(crate) const ACCESS_RTAS_READ: u32 = 0x4000;
pub(crate) const ACCESS_SHADING_RATE_SOURCE: u32 = 0x1_0000;
pub(crate) const ACCESS_NO_ACCESS: u32 = 0x8000_0000;

const READS: u32 = ACCESS_VERTEX_BUFFER
    | ACCESS_CONSTANT_BUFFER
    | ACCESS_INDEX_BUFFER
    | ACCESS_DEPTH_STENCIL_READ
    | ACCESS_SHADER_RESOURCE
    | ACCESS_INDIRECT_ARGUMENT
    | ACCESS_COPY_SOURCE
    | ACCESS_RESOLVE_SOURCE
    | ACCESS_RTAS_READ
    | ACCESS_SHADING_RATE_SOURCE;

// Rich stage bitmask (7 bits per field inside Asked(u64)).
const S_COMPUTE: u8 = 1 << 0;
const S_VERTEX: u8 = 1 << 1;
const S_PIXEL: u8 = 1 << 2;
const S_DRAW_FIXED: u8 = 1 << 3;
const S_INDIRECT: u8 = 1 << 4;
const S_COPY: u8 = 1 << 5;
const S_ALL: u8 = 1 << 6;
const S_MASK: u64 = 0x7f;

// Rich memory AccessBefore bitmask (4 bits).
const MB_UAV: u8 = 1 << 0;
const MB_COPY_DEST: u8 = 1 << 1;
const MB_RT_DS: u8 = 1 << 2;
const MB_COMMON: u8 = 1 << 3;
const MB_MASK: u64 = 0xf;

// Rich memory AccessAfter bitmask (9 bits).
const MA_SRV: u16 = 1 << 0;
const MA_CBV: u16 = 1 << 1;
const MA_VB: u16 = 1 << 2;
const MA_IB: u16 = 1 << 3;
const MA_INDIRECT: u16 = 1 << 4;
const MA_UAV: u16 = 1 << 5;
const MA_COPY_SRC: u16 = 1 << 6;
const MA_COPY_DST: u16 = 1 << 7;
const MA_COMMON: u16 = 1 << 8;
const MA_MASK: u64 = 0x1ff;

// Bit positions inside Asked(u64):
//   bits  0..3 : legacy (COMPUTE | DRAWS | UNNAMED)
//   bit   3    : had_unnamed (legacy would fall back to wildcard UAV(NULL))
//   bits  4..11: mem_before (7 bits)
//   bits 11..18: mem_after (7 bits)
//   bits 18..25: war_before (7 bits)
//   bits 25..32: war_after (7 bits)
//   bits 32..36: mem_access_before (4 bits)
//   bits 36..45: mem_access_after (9 bits)
//   bit  45    : mem_before_umbrella (title used ALL_SHADING / NON_PIXEL_SHADING)
//   bit  46    : war_before_umbrella (title used ALL_SHADING / NON_PIXEL_SHADING)
const BIT_HAD_UNNAMED: u64 = 1 << 3;
const SHIFT_MEM_BEFORE: u32 = 4;
const SHIFT_MEM_AFTER: u32 = 11;
const SHIFT_WAR_BEFORE: u32 = 18;
const SHIFT_WAR_AFTER: u32 = 25;
const SHIFT_MEM_ACC_BEFORE: u32 = 32;
const SHIFT_MEM_ACC_AFTER: u32 = 36;
const BIT_MEM_UMBRELLA: u64 = 1 << 45;
const BIT_WAR_UMBRELLA: u64 = 1 << 46;

// Per-list dirty producer stage bits (4 bits per consumer slot in DirtyTracker).
pub(crate) const DIRTY_COMPUTE: u8 = 1 << 0;
pub(crate) const DIRTY_DRAWS: u8 = 1 << 1;
pub(crate) const DIRTY_INDIRECT: u8 = 1 << 2;
pub(crate) const DIRTY_COPY: u8 = 1 << 3;
pub(crate) const DIRTY_WRITERS: u8 = DIRTY_COMPUTE | DIRTY_DRAWS | DIRTY_COPY;
pub(crate) const DIRTY_READERS: u8 = DIRTY_COMPUTE | DIRTY_DRAWS | DIRTY_INDIRECT | DIRTY_COPY;

/// Runtime sub-flags for C6a barrier optimization (`VICTORY_BARRIER_OPT=1` and
/// `VICTORY_BARRIER_OPT_MASK=war,narrow,dirty,join`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) struct OptFlags {
    pub(crate) war: bool,
    pub(crate) narrow: bool,
    pub(crate) dirty: bool,
    pub(crate) join: bool,
    /// Narrow/elide the full-GPU `place_copy`/`place_source` barriers (C6a.5).
    pub(crate) place: bool,
}

impl OptFlags {
    pub(crate) const NONE: Self = Self {
        war: false,
        narrow: false,
        dirty: false,
        join: false,
        place: false,
    };

    pub(crate) const ALL: Self = Self {
        war: true,
        narrow: true,
        dirty: true,
        join: true,
        place: true,
    };

    pub(crate) fn any(self) -> bool {
        self.war || self.narrow || self.dirty || self.join || self.place
    }

    pub(crate) fn parse_mask(raw: &str) -> Self {
        let mut flags = Self::NONE;
        for part in raw.split(',') {
            match part.trim().to_ascii_lowercase().as_str() {
                "war" => flags.war = true,
                "narrow" => flags.narrow = true,
                "dirty" => flags.dirty = true,
                "join" => flags.join = true,
                "place" => flags.place = true,
                "all" => return Self::ALL,
                "none" | "" => {}
                other => {
                    tracing::warn!(flag = other, "unknown VICTORY_BARRIER_OPT_MASK flag ignored");
                }
            }
        }
        flags
    }

    pub(crate) fn format(self) -> String {
        if !self.any() {
            return "off".into();
        }
        let mut parts = Vec::with_capacity(5);
        if self.war {
            parts.push("war");
        }
        if self.narrow {
            parts.push("narrow");
        }
        if self.dirty {
            parts.push("dirty");
        }
        if self.join {
            parts.push("join");
        }
        if self.place {
            parts.push("place");
        }
        parts.join(",")
    }
}

pub(crate) fn opt_flags() -> OptFlags {
    static FLAGS: OnceLock<OptFlags> = OnceLock::new();
    *FLAGS.get_or_init(|| {
        let enabled = std::env::var("VICTORY_BARRIER_OPT")
            .ok()
            .is_some_and(|v| matches!(v.trim(), "1" | "true" | "TRUE" | "yes" | "on"));
        if !enabled {
            return OptFlags::NONE;
        }
        match std::env::var("VICTORY_BARRIER_OPT_MASK") {
            Ok(mask) if !mask.trim().is_empty() => OptFlags::parse_mask(&mask),
            _ => OptFlags::ALL,
        }
    })
}

pub(crate) fn dirty_enabled() -> bool {
    opt_flags().dirty
}

/// Barrier calls joined in `host::rec::Rec`: `VICTORY_BARRIER_OPT` with `join`
/// (#544), or `VICTORY_JOIN_BARRIERS=1` alone (#553's switch, same joining).
pub(crate) fn join_enabled() -> bool {
    static JOIN: OnceLock<bool> = OnceLock::new();
    opt_flags().join || *JOIN.get_or_init(|| crate::switch::on("VICTORY_JOIN_BARRIERS"))
}

pub(crate) fn stats_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var("VICTORY_BARRIER_STATS")
            .ok()
            .is_some_and(|v| matches!(v.trim(), "1" | "true" | "TRUE" | "yes" | "on"))
    })
}

#[repr(C)]
struct Group {
    kind: u32,
    count: u32,
    barriers: *const u8,
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct Scope {
    pub(crate) sync_before: u32,
    pub(crate) sync_after: u32,
    pub(crate) access_before: u32,
    pub(crate) access_after: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct TextureRaw {
    scope: Scope,
    layout_before: u32,
    layout_after: u32,
    resource: *const core::ffi::c_void,
    subresources: [u32; 6],
    flags: u32,
    _pad: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct BufferRaw {
    scope: Scope,
    resource: *const core::ffi::c_void,
    offset: u64,
    size: u64,
}

const _: () = assert!(size_of::<TextureRaw>() == 64);
const _: () = assert!(size_of::<BufferRaw>() == 40);

#[cfg(windows)]
const _: () = {
    assert!(size_of::<TextureRaw>() == size_of::<D3D12_TEXTURE_BARRIER>());
    assert!(size_of::<BufferRaw>() == size_of::<D3D12_BUFFER_BARRIER>());
    assert!(
        std::mem::offset_of!(TextureRaw, layout_before)
            == std::mem::offset_of!(D3D12_TEXTURE_BARRIER, LayoutBefore)
    );
    assert!(
        std::mem::offset_of!(TextureRaw, layout_after)
            == std::mem::offset_of!(D3D12_TEXTURE_BARRIER, LayoutAfter)
    );
    assert!(
        std::mem::offset_of!(TextureRaw, resource)
            == std::mem::offset_of!(D3D12_TEXTURE_BARRIER, pResource)
    );
    assert!(
        std::mem::offset_of!(TextureRaw, subresources)
            == std::mem::offset_of!(D3D12_TEXTURE_BARRIER, Subresources)
    );
    assert!(std::mem::offset_of!(D3D12_BARRIER_SUBRESOURCE_RANGE, IndexOrFirstMipLevel) == 0);
    assert!(std::mem::offset_of!(D3D12_BARRIER_SUBRESOURCE_RANGE, NumMipLevels) == 4);
    assert!(
        std::mem::offset_of!(TextureRaw, flags)
            == std::mem::offset_of!(D3D12_TEXTURE_BARRIER, Flags)
    );
    assert!(D3D12_TEXTURE_BARRIER_FLAG_DISCARD.0 == 1);
    assert!(
        std::mem::offset_of!(BufferRaw, resource)
            == std::mem::offset_of!(D3D12_BUFFER_BARRIER, pResource)
    );
    assert!(D3D12_BARRIER_LAYOUT_COMMON.0 == 0);
    assert!(D3D12_BARRIER_LAYOUT_GENERIC_READ.0 == 1);
    assert!(D3D12_BARRIER_LAYOUT_RENDER_TARGET.0 == 2);
    assert!(D3D12_BARRIER_LAYOUT_UNORDERED_ACCESS.0 == 3);
    assert!(D3D12_BARRIER_LAYOUT_DEPTH_STENCIL_WRITE.0 == 4);
    assert!(D3D12_BARRIER_LAYOUT_DEPTH_STENCIL_READ.0 == 5);
    assert!(D3D12_BARRIER_LAYOUT_SHADER_RESOURCE.0 == 6);
    assert!(D3D12_BARRIER_LAYOUT_COPY_SOURCE.0 == 7);
    assert!(D3D12_BARRIER_LAYOUT_COPY_DEST.0 == 8);
    assert!(D3D12_BARRIER_LAYOUT_RESOLVE_SOURCE.0 == 9);
    assert!(D3D12_BARRIER_LAYOUT_RESOLVE_DEST.0 == 10);
    assert!(D3D12_BARRIER_LAYOUT_SHADING_RATE_SOURCE.0 == 11);
    assert!(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COMMON.0 == 18);
    assert!(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_GENERIC_READ.0 == 19);
    assert!(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_UNORDERED_ACCESS.0 == 20);
    assert!(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_SHADER_RESOURCE.0 == 21);
    assert!(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COPY_SOURCE.0 == 22);
    assert!(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COPY_DEST.0 == 23);
    assert!(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COMMON.0 == 24);
    assert!(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_GENERIC_READ.0 == 25);
    assert!(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_UNORDERED_ACCESS.0 == 26);
    assert!(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_SHADER_RESOURCE.0 == 27);
    assert!(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COPY_SOURCE.0 == 28);
    assert!(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COPY_DEST.0 == 29);
    assert!(D3D12_BARRIER_LAYOUT_UNDEFINED.0 == -1);
    assert!(D3D12_BARRIER_ACCESS_RENDER_TARGET.0 == 0x8);
    assert!(D3D12_BARRIER_ACCESS_UNORDERED_ACCESS.0 == 0x10);
    assert!(D3D12_BARRIER_ACCESS_DEPTH_STENCIL_WRITE.0 == 0x20);
    assert!(D3D12_BARRIER_ACCESS_DEPTH_STENCIL_READ.0 == 0x40);
    assert!(D3D12_BARRIER_ACCESS_SHADER_RESOURCE.0 == 0x80);
    assert!(D3D12_BARRIER_ACCESS_COPY_DEST.0 == 0x400);
    assert!(D3D12_BARRIER_ACCESS_COPY_SOURCE.0 == 0x800);
    assert!(D3D12_BARRIER_ACCESS_RESOLVE_DEST.0 == 0x1000);
    assert!(D3D12_BARRIER_ACCESS_RESOLVE_SOURCE.0 == 0x2000);
    assert!(D3D12_BARRIER_ACCESS_SHADING_RATE_SOURCE.0 == 0x1_0000);
    assert!(D3D12_BARRIER_ACCESS_NO_ACCESS.0 as u32 == 0x8000_0000);
    assert!(D3D12_RESOURCE_STATE_RENDER_TARGET.0 == 0x4);
    assert!(D3D12_RESOURCE_STATE_UNORDERED_ACCESS.0 == 0x8);
    assert!(D3D12_RESOURCE_STATE_DEPTH_WRITE.0 == 0x10);
    assert!(D3D12_RESOURCE_STATE_DEPTH_READ.0 == 0x20);
    assert!(D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE.0 == 0x40);
    assert!(D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE.0 == 0x80);
    assert!(D3D12_RESOURCE_STATE_COPY_DEST.0 == 0x400);
    assert!(D3D12_RESOURCE_STATE_COPY_SOURCE.0 == 0x800);
    assert!(D3D12_RESOURCE_STATE_RESOLVE_DEST.0 == 0x1000);
    assert!(D3D12_RESOURCE_STATE_RESOLVE_SOURCE.0 == 0x2000);
    assert!(D3D12_RESOURCE_STATE_SHADING_RATE_SOURCE.0 == 0x100_0000);
};

/// Forward guest `D3D12_TEXTURE_BARRIER` groups as resource-scoped host texture
/// barriers (`VICTORY_TEXTURE_BARRIERS=1`; off unless set).
pub(crate) fn texture_barriers_on() -> bool {
    #[cfg(windows)]
    {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| crate::switch::on("VICTORY_TEXTURE_BARRIERS"))
    }
    #[cfg(not(windows))]
    {
        false
    }
}

    #[cfg(test)]
    pub(crate) const NONE: Asked = Asked(0);
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Asked(u64);

impl Asked {
    pub(crate) const ALL: Asked = Asked(
        (SHADERS | UNNAMED) as u64
            | BIT_HAD_UNNAMED
            | ((S_ALL as u64) << SHIFT_MEM_BEFORE)
            | ((S_ALL as u64) << SHIFT_MEM_AFTER)
            | ((MB_COMMON as u64) << SHIFT_MEM_ACC_BEFORE)
            | ((MA_COMMON as u64) << SHIFT_MEM_ACC_AFTER),
    );
    #[cfg(test)]
    pub(crate) const NONE: Asked = Asked(0);

    pub(crate) unsafe fn of(count: u32, groups: *const u8) -> Asked {
        if groups.is_null() || count > MOST {
            return Asked::ALL;
        }
        let mut asked = 0u64;
        for g in 0..count as usize {
            let group = unsafe { groups.cast::<Group>().add(g).read_unaligned() };
            let stride = match group.kind {
                GLOBAL => 16,
                TEXTURE => 64,
                BUFFER => 40,
                _ => return Asked::ALL,
            };
            if group.count > MOST || (group.count > 0 && group.barriers.is_null()) {
                return Asked::ALL;
            }
            for b in 0..group.count as usize {
                let scope = unsafe {
                    group
                        .barriers
                        .add(b * stride)
                        .cast::<Scope>()
                        .read_unaligned()
                };
                #[cfg(all(windows, feature = "diagnostics"))]
                seen(group.kind, scope);
                asked |= encode_scope(group.kind, scope);
            }
        }
        Asked(asked)
    }

    #[cfg(test)]
    pub(crate) fn from_scopes(scopes: &[(u32, Scope)]) -> Asked {
        let mut word = 0u64;
        for &(kind, scope) in scopes {
            word |= encode_scope(kind, scope);
        }
        Asked(word)
    }

    pub(crate) fn word(self) -> u64 {
        self.0
    }

    pub(crate) fn from_word(word: u64) -> Asked {
        Asked(word)
    }

    pub(crate) fn stages(self) -> u8 {
        (self.0 as u8) & SHADERS
    }

    pub(crate) fn named(self) -> bool {
        (self.0 as u8) & UNNAMED == 0
    }

    pub(crate) fn is_none(self) -> bool {
        self.0 == 0
    }

    pub(crate) fn merge(self, other: Asked) -> Asked {
        Asked(self.0 | other.0)
    }

    pub(crate) fn had_unnamed(self) -> bool {
        self.0 & BIT_HAD_UNNAMED != 0
    }

    fn mem_before(self) -> u8 {
        ((self.0 >> SHIFT_MEM_BEFORE) & S_MASK) as u8
    }

    fn mem_after(self) -> u8 {
        ((self.0 >> SHIFT_MEM_AFTER) & S_MASK) as u8
    }

    fn war_before(self) -> u8 {
        ((self.0 >> SHIFT_WAR_BEFORE) & S_MASK) as u8
    }

    fn war_after(self) -> u8 {
        ((self.0 >> SHIFT_WAR_AFTER) & S_MASK) as u8
    }

    fn mem_access_before(self) -> u8 {
        ((self.0 >> SHIFT_MEM_ACC_BEFORE) & MB_MASK) as u8
    }

    fn mem_access_after(self) -> u16 {
        ((self.0 >> SHIFT_MEM_ACC_AFTER) & MA_MASK) as u16
    }

    pub(crate) fn is_noop(self) -> bool {
        self.mem_before() == 0 && self.war_before() == 0
    }

    /// Shader stages to pass to `draw::State::synced` so indirect-argument
    /// clamping batches stay conservatively invalidated.
    pub(crate) fn batch_sync_stages(self) -> u8 {
        if !self.named() {
            return SHADERS;
        }
        self.stages()
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct TextureWait {
    pub(crate) resource: u64,
    pub(crate) sync_before: u32,
    pub(crate) sync_after: u32,
    pub(crate) access_before: u32,
    pub(crate) access_after: u32,
    pub(crate) layout_before: u32,
    pub(crate) layout_after: u32,
}

const _: () = assert!(size_of::<TextureWait>() == 32 && align_of::<TextureWait>() == 8);

impl TextureWait {
    pub(crate) fn scoped_states(self) -> Option<(u32, u32)> {
        if self.resource == 0
            || [self.sync_before, self.sync_after]
                .into_iter()
                .any(|sync| sync == 0 || sync & !SUPPORTED_SYNCS != 0)
        {
            return None;
        }
        let (before, after) = (self.before_state()?, self.after_state()?);
        matches!((before, after), (0x8, 0x8 | 0xC0)).then_some((before, after))
    }

    pub(crate) fn asked(self) -> Asked {
        Asked(u64::from(waited(
            TEXTURE,
            Scope {
                sync_before: self.sync_before,
                sync_after: self.sync_after,
                access_before: self.access_before,
                access_after: self.access_after,
            },
        )))
    }

    pub(crate) fn before_state(self) -> Option<u32> {
        barrier_state(self.layout_before, self.access_before)
    }

    pub(crate) fn after_state(self) -> Option<u32> {
        barrier_state(self.layout_after, self.access_after)
    }
}

pub(crate) struct Plan {
    pub(crate) global: Asked,
    pub(crate) all_stages: u8,
    pub(crate) textures: Vec<TextureWait>,
    pub(crate) buffer_count: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ScopeFallback {
    GlobalDependency,
    Empty,
    Disabled,
    Legacy,
    Unsupported,
    Unresolved,
    Duplicate,
}

pub(crate) struct Scoped<T> {
    pub(crate) copy: T,
    pub(crate) before: u32,
    pub(crate) after: u32,
    pub(crate) action: TextureAction,
}

/// Shared preflight for direct and thin calls. The caller supplies live host
/// copies and validates the whole batch against tracked state before emission.
pub(crate) fn scope_textures<T>(
    asked: Asked,
    textures: &[TextureWait],
    enabled: bool,
    precise: bool,
    mut resolve: impl FnMut(u64) -> Option<(usize, u32, T)>,
) -> Result<Vec<Scoped<T>>, ScopeFallback> {
    if !asked.is_none() {
        return Err(ScopeFallback::GlobalDependency);
    }
    if textures.is_empty() {
        return Err(ScopeFallback::Empty);
    }
    if !enabled {
        return Err(ScopeFallback::Disabled);
    }
    if !precise {
        return Err(ScopeFallback::Legacy);
    }
    let mut resolved = Vec::with_capacity(textures.len());
    let mut keys = Vec::new();
    for &tw in textures {
        let (before, after) = tw.scoped_states().ok_or(ScopeFallback::Unsupported)?;
        let (key, flags, copy) = resolve(tw.resource).ok_or(ScopeFallback::Unresolved)?;
        let action = classify_normal_texture(flags, before, after);
        if matches!(action, TextureAction::FallbackGlobal) {
            return Err(ScopeFallback::Unsupported);
        }
        if textures.len() > 1 {
            keys.push(key);
        }
        resolved.push(Scoped {
            copy,
            before,
            after,
            action,
        });
    }
    keys.sort_unstable();
    if keys.windows(2).any(|w| w[0] == w[1]) {
        return Err(ScopeFallback::Duplicate);
    }
    Ok(resolved)
}

fn eligible_texture_wait(raw: &TextureRaw, waited_stages: u8) -> bool {
    if waited_stages == 0 || (waited_stages & UNNAMED) != 0 {
        return false;
    }
    if raw.resource.is_null() || raw.flags != 0 {
        return false;
    }
    // Whole-resource barriers only: IndexOrFirstMipLevel == u32::MAX, NumMipLevels == 0.
    if raw.subresources[0] != u32::MAX || raw.subresources[1] != 0 {
        return false;
    }
    if raw.scope.sync_before == 0 || (raw.scope.sync_before & !SUPPORTED_SYNCS) != 0 {
        return false;
    }
    if raw.scope.sync_after == 0 || (raw.scope.sync_after & !SUPPORTED_SYNCS) != 0 {
        return false;
    }
    matches!(
        (
            barrier_state(raw.layout_before, raw.scope.access_before),
            barrier_state(raw.layout_after, raw.scope.access_after),
        ),
        (Some(0x8), Some(0x8 | 0xC0))
    )
}

impl Plan {
    pub(crate) unsafe fn of(count: u32, groups: *const u8) -> Plan {
        if groups.is_null() || count > MOST {
            return Plan {
                global: Asked::ALL,
                all_stages: SHADERS,
                textures: Vec::new(),
                buffer_count: 0,
            };
        }
        let mut global = 0u8;
        let mut all_stages = 0u8;
        let mut textures = Vec::new();
        let mut buffer_count = 0u32;
        for g in 0..count as usize {
            let group = unsafe { groups.cast::<Group>().add(g).read_unaligned() };
            if group.count > MOST || (group.count > 0 && group.barriers.is_null()) {
                return Plan {
                    global: Asked::ALL,
                    all_stages: SHADERS,
                    textures: Vec::new(),
                    buffer_count: 0,
                };
            }
            match group.kind {
                GLOBAL => {
                    for b in 0..group.count as usize {
                        let scope =
                            unsafe { group.barriers.add(b * 16).cast::<Scope>().read_unaligned() };
                        #[cfg(all(windows, feature = "diagnostics"))]
                        seen(group.kind, scope);
                        let w = waited(GLOBAL, scope);
                        if w != 0 {
                            global |= w;
                            all_stages |= if w & UNNAMED != 0 {
                                SHADERS
                            } else {
                                w & SHADERS
                            };
                        }
                    }
                }
                TEXTURE => {
                    for b in 0..group.count as usize {
                        let raw = unsafe {
                            group
                                .barriers
                                .add(b * 64)
                                .cast::<TextureRaw>()
                                .read_unaligned()
                        };
                        #[cfg(all(windows, feature = "diagnostics"))]
                        seen(group.kind, raw.scope);
                        let w = waited(TEXTURE, raw.scope);
                        if w == 0 {
                            continue;
                        }
                        all_stages |= if w & UNNAMED != 0 {
                            SHADERS
                        } else {
                            w & SHADERS
                        };
                        if eligible_texture_wait(&raw, w) {
                            textures.push(TextureWait {
                                resource: raw.resource as usize as u64,
                                sync_before: raw.scope.sync_before,
                                sync_after: raw.scope.sync_after,
                                access_before: raw.scope.access_before,
                                access_after: raw.scope.access_after,
                                layout_before: raw.layout_before,
                                layout_after: raw.layout_after,
                            });
                        } else {
                            global |= w;
                        }
                    }
                }
                BUFFER => {
                    for b in 0..group.count as usize {
                        let raw = unsafe {
                            group
                                .barriers
                                .add(b * 40)
                                .cast::<BufferRaw>()
                                .read_unaligned()
                        };
                        #[cfg(all(windows, feature = "diagnostics"))]
                        seen(group.kind, raw.scope);
                        let w = waited(BUFFER, raw.scope);
                        if w != 0 {
                            global |= w;
                            all_stages |= if w & UNNAMED != 0 {
                                SHADERS
                            } else {
                                w & SHADERS
                            };
                            buffer_count = buffer_count.saturating_add(1);
                        }
                    }
                }
                _ => {
                    return Plan {
                        global: Asked::ALL,
                        all_stages: SHADERS,
                        textures: Vec::new(),
                        buffer_count: 0,
                    };
                }
            }
        }
        Plan {
            global: Asked(u64::from(global)),
            all_stages,
            textures,
            buffer_count,
        }
    }

    pub(crate) fn fallback_asked(&self) -> Asked {
        self.textures
            .iter()
            .fold(self.global, |asked, tw| asked.merge(tw.asked()))
    }
}

/// Maps an explicitly supported enhanced barrier `(layout, access)` pair into
/// legacy host `D3D12_RESOURCE_STATES` bits, returning `None` for unsupported,
/// ambiguous, `DISCARD`, `UNDEFINED`, or unknown combinations.
pub(crate) fn barrier_state(layout: u32, access: u32) -> Option<u32> {
    const UNORDERED_ACCESS: u32 = 3;
    const SHADER_RESOURCE: u32 = 6;
    const DIRECT_UNORDERED_ACCESS: u32 = 20;
    const DIRECT_SHADER_RESOURCE: u32 = 21;
    const COMPUTE_UNORDERED_ACCESS: u32 = 26;
    const COMPUTE_SHADER_RESOURCE: u32 = 27;
    const ACC_UNORDERED: u32 = 0x10;
    const ACC_SHADER_RESOURCE: u32 = 0x80;

    match (layout, access) {
        (UNORDERED_ACCESS | DIRECT_UNORDERED_ACCESS | COMPUTE_UNORDERED_ACCESS, ACC_UNORDERED) => {
            Some(0x8)
        }
        (
            SHADER_RESOURCE | DIRECT_SHADER_RESOURCE | COMPUTE_SHADER_RESOURCE,
            ACC_SHADER_RESOURCE,
        ) => Some(0xC0),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum TextureAction {
    Transition(u32, u32),
    Uav,
    FallbackGlobal,
}

/// Chooses the legacy host barrier for a non-twinned texture after masking states for `flags`.
pub(crate) fn classify_normal_texture(flags: u32, before: u32, after: u32) -> TextureAction {
    const ALLOW_UNORDERED_ACCESS: u32 = 0x4;
    const UNORDERED_STATE: u32 = 0x8;
    const SHADER_RESOURCE_STATE: u32 = 0xC0;
    if before == UNORDERED_STATE && after == SHADER_RESOURCE_STATE {
        TextureAction::Transition(before, after)
    } else if before == UNORDERED_STATE
        && after == UNORDERED_STATE
        && (flags & ALLOW_UNORDERED_ACCESS) != 0
    {
        TextureAction::Uav
    } else {
        TextureAction::FallbackGlobal
    }
}

const DRAWING: u32 = 0x2 | 0x4 | 0x8 | 0x10 | 0x20 | 0x40;
const COMPUTING: u32 = 0x80 | 0x800;
const SHADING: u32 = 0x1000 | 0x2000;
const SUPPORTED_SYNCS: u32 = DRAWING | COMPUTING | SHADING;


fn is_pure_read(access: u32) -> bool {
    access != 0 && (access & !READS) == 0
}

fn decode_sync(sync: u32) -> (u8, bool) {
    if sync == SYNC_NONE {
        return (0, false);
    }
    const KNOWN: u32 = SYNC_DRAW
        | SYNC_INDEX_INPUT
        | SYNC_VERTEX_SHADING
        | SYNC_PIXEL_SHADING
        | SYNC_DEPTH_STENCIL
        | SYNC_RENDER_TARGET
        | SYNC_COMPUTE_SHADING
        | SYNC_COPY
        | SYNC_EXECUTE_INDIRECT
        | SYNC_ALL_SHADING
        | SYNC_NON_PIXEL_SHADING
        | SYNC_CLEAR_UAV;
    let mut stages = 0u8;
    let umbrella = sync & (SYNC_ALL_SHADING | SYNC_NON_PIXEL_SHADING) != 0;
    if sync & !KNOWN != 0 {
        return (S_ALL, umbrella);
    }
    if sync & (SYNC_COMPUTE_SHADING | SYNC_CLEAR_UAV) != 0 {
        stages |= S_COMPUTE;
    }
    if sync & SYNC_VERTEX_SHADING != 0 {
        stages |= S_VERTEX;
    }
    if sync & SYNC_PIXEL_SHADING != 0 {
        stages |= S_PIXEL;
    }
    if sync & (SYNC_DRAW | SYNC_INDEX_INPUT | SYNC_DEPTH_STENCIL | SYNC_RENDER_TARGET) != 0 {
        stages |= S_DRAW_FIXED;
    }
    if sync & SYNC_EXECUTE_INDIRECT != 0 {
        stages |= S_INDIRECT;
    }
    if sync & SYNC_COPY != 0 {
        stages |= S_COPY;
    }
    if sync & SYNC_ALL_SHADING != 0 {
        stages |= S_COMPUTE | S_VERTEX | S_PIXEL;
    }
    if sync & SYNC_NON_PIXEL_SHADING != 0 {
        stages |= S_COMPUTE | S_VERTEX;
    }
    (stages, umbrella)
}

fn decode_access_before(access: u32) -> u8 {
    if access == ACCESS_COMMON {
        return MB_COMMON;
    }
    // Only write bits require writeback on AccessBefore.
    let writes = access & !READS;
    if writes == 0 {
        return MB_COMMON;
    }
    const KNOWN_WRITES: u32 = ACCESS_UNORDERED_ACCESS
        | ACCESS_COPY_DEST
        | ACCESS_RENDER_TARGET
        | ACCESS_DEPTH_STENCIL_WRITE;
    if writes & !KNOWN_WRITES != 0 {
        return MB_COMMON;
    }
    let mut bits = 0u8;
    if writes & ACCESS_UNORDERED_ACCESS != 0 {
        bits |= MB_UAV;
    }
    if writes & ACCESS_COPY_DEST != 0 {
        bits |= MB_COPY_DEST;
    }
    if writes & (ACCESS_RENDER_TARGET | ACCESS_DEPTH_STENCIL_WRITE) != 0 {
        bits |= MB_RT_DS;
    }
    bits
}

fn decode_access_after(access: u32) -> u16 {
    if access == ACCESS_NO_ACCESS {
        return 0;
    }
    if access == ACCESS_COMMON {
        return MA_COMMON;
    }
    const KNOWN_AFTER: u32 = ACCESS_SHADER_RESOURCE
        | ACCESS_CONSTANT_BUFFER
        | ACCESS_VERTEX_BUFFER
        | ACCESS_INDEX_BUFFER
        | ACCESS_INDIRECT_ARGUMENT
        | ACCESS_UNORDERED_ACCESS
        | ACCESS_COPY_SOURCE
        | ACCESS_COPY_DEST;
    if access & !KNOWN_AFTER != 0 {
        return MA_COMMON;
    }
    let mut bits = 0u16;
    if access & ACCESS_SHADER_RESOURCE != 0 {
        bits |= MA_SRV;
    }
    if access & ACCESS_CONSTANT_BUFFER != 0 {
        bits |= MA_CBV;
    }
    if access & ACCESS_VERTEX_BUFFER != 0 {
        bits |= MA_VB;
    }
    if access & ACCESS_INDEX_BUFFER != 0 {
        bits |= MA_IB;
    }
    if access & ACCESS_INDIRECT_ARGUMENT != 0 {
        bits |= MA_INDIRECT;
    }
    if access & ACCESS_UNORDERED_ACCESS != 0 {
        bits |= MA_UAV;
    }
    if access & ACCESS_COPY_SOURCE != 0 {
        bits |= MA_COPY_SRC;
    }
    if access & ACCESS_COPY_DEST != 0 {
        bits |= MA_COPY_DST;
    }
    bits
}

fn waited(kind: u32, scope: Scope) -> u8 {
    const DRAWING: u32 = SYNC_DRAW
        | SYNC_INDEX_INPUT
        | SYNC_VERTEX_SHADING
        | SYNC_PIXEL_SHADING
        | SYNC_DEPTH_STENCIL
        | SYNC_RENDER_TARGET;
    const COMPUTING: u32 = SYNC_COMPUTE_SHADING | SYNC_EXECUTE_INDIRECT;
    const SHADING: u32 = SYNC_ALL_SHADING | SYNC_NON_PIXEL_SHADING;
    if scope.sync_before == SYNC_NONE || scope.access_before == ACCESS_NO_ACCESS {
        return 0;
    }
    if is_pure_read(scope.access_before)
        && (is_pure_read(scope.access_after) || scope.access_after == ACCESS_NO_ACCESS)
    {
        return 0;
    }
    if kind == TEXTURE {
        let unordered = |access: u32| {
            access == ACCESS_COMMON
                || (access != ACCESS_NO_ACCESS && access & ACCESS_UNORDERED_ACCESS != 0)
        };
        if !unordered(scope.access_before) && !unordered(scope.access_after) {
            return 0;
        }
    }
    if scope.sync_before & !SUPPORTED_SYNCS != 0 {
        return SHADERS | UNNAMED;
    }
    let mut stages = 0;
    if scope.sync_before & (COMPUTING | SHADING) != 0 {
        stages |= COMPUTE;
    }
    if scope.sync_before & (DRAWING | SHADING) != 0 {
        stages |= DRAWS;
    }
    stages
}

fn encode_scope(kind: u32, scope: Scope) -> u64 {
    let legacy = waited(kind, scope);
    if legacy == 0 {
        return 0;
    }
    let mut word = u64::from(legacy);
    if legacy & UNNAMED != 0 {
        word |= BIT_HAD_UNNAMED;
    }
    let (before_stages, before_umbrella) = decode_sync(scope.sync_before);
    let (after_stages, _) = decode_sync(scope.sync_after);

    if is_pure_read(scope.access_before) {
        // Pure WAR (READ -> WRITE / COMMON): only needs an execution barrier.
        // Note: RAR and READ -> NO_ACCESS were already filtered out by `waited`.
        if after_stages != 0 {
            word |= u64::from(before_stages) << SHIFT_WAR_BEFORE;
            word |= u64::from(after_stages) << SHIFT_WAR_AFTER;
            if before_umbrella {
                word |= BIT_WAR_UMBRELLA;
            }
        }
    } else {
        // RAW / WAW / COMMON: requires memory writeback + consumer invalidation.
        let mb = decode_access_before(scope.access_before);
        let ma = decode_access_after(scope.access_after);
        word |= u64::from(before_stages) << SHIFT_MEM_BEFORE;
        word |= u64::from(after_stages) << SHIFT_MEM_AFTER;
        word |= u64::from(mb) << SHIFT_MEM_ACC_BEFORE;
        word |= u64::from(ma) << SHIFT_MEM_ACC_AFTER;
        if before_umbrella {
            word |= BIT_MEM_UMBRELLA;
        }
    }
    word
}

/// Lock-free per-`HostList` dependency tracker.
///
/// Packs 10 4-bit producer masks (40 bits total) into one `AtomicU64`:
/// - Slots 0..6: unsynced producer WRITES for each consumer access class
///   (`COMPUTE_SRV`, `COMPUTE_UAV`, `DRAWS_SRV`, `DRAWS_UAV`, `INDIRECT`, `COPY`)
/// - Slots 6..10: unsynced producer READS for each consumer execution stage
///   (`COMPUTE`, `DRAWS`, `INDIRECT`, `COPY`)
///
/// Cross-list safety invariant: initialized to `INIT` (all writers and all
/// readers dirty) on every new or reset `HostList`, so the first barrier in a
/// list NEVER narrows away dependencies from earlier lists in the same
/// submission.
pub(crate) struct DirtyTracker(AtomicU64);

const SLOT_W_COMPUTE_SRV: u32 = 0;
const SLOT_W_COMPUTE_UAV: u32 = 4;
const SLOT_W_DRAWS_SRV: u32 = 8;
const SLOT_W_DRAWS_UAV: u32 = 12;
const SLOT_W_INDIRECT: u32 = 16;
const SLOT_W_COPY: u32 = 20;
const SLOT_R_COMPUTE: u32 = 24;

impl DirtyTracker {
    const INIT: u64 = (DIRTY_WRITERS as u64) * 0x0011_1111u64
        | (((DIRTY_READERS as u64) * 0x1111u64) << 24);

    pub(crate) fn new() -> Self {
        Self(AtomicU64::new(Self::INIT))
    }

    pub(crate) fn reset(&self) {
        self.0.store(Self::INIT, Ordering::Relaxed);
    }

    #[inline]
    pub(crate) fn mark(&self, write_stages: u8, read_stages: u8) {
        let w = u64::from(write_stages & 0xf) * 0x0011_1111u64;
        let r = (u64::from(read_stages & 0xf) * 0x1111u64) << 24;
        if w | r != 0 {
            self.0.fetch_or(w | r, Ordering::Relaxed);
        }
    }

    #[cfg(test)]
    pub(crate) fn raw(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }

    fn slot(state: u64, shift: u32) -> u8 {
        ((state >> shift) & 0xf) as u8
    }

    fn write_consumer_slots(after_stages: u8, after_access: u16) -> u8 {
        // Bitmask of slots 0..6 covered by (after_stages, after_access).
        if after_stages == 0 || after_access == 0 {
            return 0;
        }
        if after_stages & S_ALL != 0 {
            return 0x3f;
        }
        let mut slots = 0u8;
        let full_uav = after_access & (MA_UAV | MA_COMMON) != 0;
        if after_stages & S_COMPUTE != 0 {
            if full_uav {
                slots |= (1 << 0) | (1 << 1);
            } else if after_access & (MA_SRV | MA_CBV) != 0 {
                slots |= 1 << 0;
            }
        }
        if after_stages & (S_VERTEX | S_PIXEL | S_DRAW_FIXED) != 0 {
            if full_uav {
                slots |= (1 << 2) | (1 << 3);
            } else if after_access & (MA_SRV | MA_CBV | MA_VB | MA_IB) != 0 {
                slots |= 1 << 2;
            }
        }
        if after_stages & S_INDIRECT != 0 && after_access & (MA_INDIRECT | MA_COMMON) != 0 {
            slots |= 1 << 4;
        }
        if after_stages & S_COPY != 0 && after_access & (MA_COPY_SRC | MA_COPY_DST | MA_COMMON) != 0
        {
            slots |= 1 << 5;
        }
        slots
    }

    fn read_consumer_slots(after_stages: u8) -> u8 {
        // Bitmask of slots 0..4 (for R_COMPUTE..R_COPY) covered by after_stages.
        if after_stages == 0 {
            return 0;
        }
        if after_stages & S_ALL != 0 {
            return 0x0f;
        }
        let mut slots = 0u8;
        if after_stages & S_COMPUTE != 0 {
            slots |= 1 << 0;
        }
        if after_stages & (S_VERTEX | S_PIXEL | S_DRAW_FIXED) != 0 {
            slots |= 1 << 1;
        }
        if after_stages & S_INDIRECT != 0 {
            slots |= 1 << 2;
        }
        if after_stages & S_COPY != 0 {
            slots |= 1 << 3;
        }
        slots
    }

    fn dirty_producers_for_writes(state: u64, after_stages: u8, after_access: u16) -> u8 {
        let slots = Self::write_consumer_slots(after_stages, after_access);
        if slots == 0 {
            // Release-only / unknown consumer: keep conservative union of all write slots.
            return Self::slot(state, SLOT_W_COMPUTE_SRV)
                | Self::slot(state, SLOT_W_COMPUTE_UAV)
                | Self::slot(state, SLOT_W_DRAWS_SRV)
                | Self::slot(state, SLOT_W_DRAWS_UAV)
                | Self::slot(state, SLOT_W_INDIRECT)
                | Self::slot(state, SLOT_W_COPY);
        }
        let mut dirty = 0u8;
        for i in 0..6u32 {
            if slots & (1 << i) != 0 {
                dirty |= Self::slot(state, i * 4);
            }
        }
        dirty
    }

    fn dirty_producers_for_reads(state: u64, after_stages: u8) -> u8 {
        let slots = Self::read_consumer_slots(after_stages);
        let mut dirty = 0u8;
        for i in 0..4u32 {
            if slots & (1 << i) != 0 {
                dirty |= Self::slot(state, SLOT_R_COMPUTE + i * 4);
            }
        }
        dirty
    }

    fn intersect_stages(requested: u8, dirty_producers: u8) -> u8 {
        if requested & S_ALL != 0 {
            // Never narrow explicit ALL / RTAS / SPLIT barriers.
            return requested;
        }
        let mut out = 0u8;
        if requested & S_COMPUTE != 0 && dirty_producers & DIRTY_COMPUTE != 0 {
            out |= S_COMPUTE;
        }
        if dirty_producers & DIRTY_DRAWS != 0 {
            out |= requested & (S_VERTEX | S_PIXEL | S_DRAW_FIXED);
        }
        if requested & S_INDIRECT != 0 && dirty_producers & DIRTY_INDIRECT != 0 {
            out |= S_INDIRECT;
        }
        if requested & S_COPY != 0 && dirty_producers & DIRTY_COPY != 0 {
            out |= S_COPY;
        }
        out
    }

    fn fully_synced_producers(emitted_before: u8) -> u8 {
        if emitted_before & S_ALL != 0 {
            return DIRTY_READERS;
        }
        let mut p = 0u8;
        if emitted_before & S_COMPUTE != 0 {
            p |= DIRTY_COMPUTE;
        }
        // Only clear DIRTY_DRAWS if all shader draw stages (both VERTEX and PIXEL)
        // or full DRAW_FIXED were synchronized.
        if (emitted_before & S_DRAW_FIXED != 0)
            || (emitted_before & (S_VERTEX | S_PIXEL) == (S_VERTEX | S_PIXEL))
        {
            p |= DIRTY_DRAWS;
        }
        if emitted_before & S_INDIRECT != 0 {
            p |= DIRTY_INDIRECT;
        }
        if emitted_before & S_COPY != 0 {
            p |= DIRTY_COPY;
        }
        p
    }

    fn clear_reads(&self, emitted_before: u8, emitted_after: u8) {
        let producers = Self::fully_synced_producers(emitted_before);
        let slots = Self::read_consumer_slots(emitted_after);
        if producers == 0 || slots == 0 {
            return;
        }
        let mut clear = 0u64;
        for i in 0..4u32 {
            if slots & (1 << i) != 0 {
                clear |= u64::from(producers) << (SLOT_R_COMPUTE + i * 4);
            }
        }
        self.0.fetch_and(!clear, Ordering::Relaxed);
    }

    fn clear_writes(
        &self,
        emitted_before: u8,
        emitted_after: u8,
        access_before: u8,
        access_after: u16,
    ) {
        let synced = Self::fully_synced_producers(emitted_before);
        if synced == 0 {
            return;
        }
        let flushed = if access_before & MB_COMMON != 0 {
            synced
        } else {
            let mut f = 0u8;
            if access_before & MB_UAV != 0 {
                f |= synced & (DIRTY_COMPUTE | DIRTY_DRAWS);
            }
            if access_before & MB_COPY_DEST != 0 {
                f |= synced & DIRTY_COPY;
            }
            f
        };
        let slots = Self::write_consumer_slots(emitted_after, access_after);
        if flushed == 0 || slots == 0 {
            return;
        }
        let mut clear = 0u64;
        for i in 0..6u32 {
            if slots & (1 << i) != 0 {
                clear |= u64::from(flushed) << (i * 4);
            }
        }
        self.0.fetch_and(!clear, Ordering::Relaxed);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct GlobalSpec {
    pub(crate) sync_before: u32,
    pub(crate) sync_after: u32,
    pub(crate) access_before: u32,
    pub(crate) access_after: u32,
    pub(crate) war_exec: bool,
    pub(crate) narrowed_before: bool,
    pub(crate) narrowed_after: bool,
    pub(crate) uav_null_elim: bool,
}

#[cfg(windows)]
const _: () = {
    assert!(SYNC_NONE as i32 == D3D12_BARRIER_SYNC_NONE.0);
    assert!(SYNC_ALL as i32 == D3D12_BARRIER_SYNC_ALL.0);
    assert!(SYNC_DRAW as i32 == D3D12_BARRIER_SYNC_DRAW.0);
    assert!(SYNC_VERTEX_SHADING as i32 == D3D12_BARRIER_SYNC_VERTEX_SHADING.0);
    assert!(SYNC_PIXEL_SHADING as i32 == D3D12_BARRIER_SYNC_PIXEL_SHADING.0);
    assert!(SYNC_COMPUTE_SHADING as i32 == D3D12_BARRIER_SYNC_COMPUTE_SHADING.0);
    assert!(SYNC_COPY as i32 == D3D12_BARRIER_SYNC_COPY.0);
    assert!(SYNC_EXECUTE_INDIRECT as i32 == D3D12_BARRIER_SYNC_EXECUTE_INDIRECT.0);
    assert!(SYNC_ALL_SHADING as i32 == D3D12_BARRIER_SYNC_ALL_SHADING.0);
    assert!(ACCESS_COMMON as i32 == D3D12_BARRIER_ACCESS_COMMON.0);
    assert!(ACCESS_UNORDERED_ACCESS as i32 == D3D12_BARRIER_ACCESS_UNORDERED_ACCESS.0);
    assert!(ACCESS_SHADER_RESOURCE as i32 == D3D12_BARRIER_ACCESS_SHADER_RESOURCE.0);
    assert!(ACCESS_INDIRECT_ARGUMENT as i32 == D3D12_BARRIER_ACCESS_INDIRECT_ARGUMENT.0);
    assert!(ACCESS_COPY_DEST as i32 == D3D12_BARRIER_ACCESS_COPY_DEST.0);
    assert!(ACCESS_COPY_SOURCE as i32 == D3D12_BARRIER_ACCESS_COPY_SOURCE.0);
    assert!(ACCESS_NO_ACCESS as i32 == D3D12_BARRIER_ACCESS_NO_ACCESS.0);
};

#[cfg(windows)]
impl GlobalSpec {
    pub(crate) fn to_d3d12(self) -> D3D12_GLOBAL_BARRIER {
        D3D12_GLOBAL_BARRIER {
            SyncBefore: D3D12_BARRIER_SYNC(self.sync_before as i32),
            SyncAfter: D3D12_BARRIER_SYNC(self.sync_after as i32),
            AccessBefore: D3D12_BARRIER_ACCESS(self.access_before as i32),
            AccessAfter: D3D12_BARRIER_ACCESS(self.access_after as i32),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum BarrierPlan {
    Skip { elided: bool },
    Global(GlobalSpec),
    LegacyUav,
}

fn stages_to_d3d12_sync(stages: u8) -> u32 {
    if stages == 0 {
        return SYNC_NONE;
    }
    if stages & S_ALL != 0 {
        return SYNC_ALL;
    }
    let mut sync = 0u32;
    if stages & S_COMPUTE != 0 {
        sync |= SYNC_COMPUTE_SHADING;
    }
    if stages & S_DRAW_FIXED != 0 {
        // SYNC_DRAW already includes INDEX_INPUT | VERTEX | PIXEL | DS | RT.
        sync |= SYNC_DRAW;
    } else {
        if stages & S_VERTEX != 0 {
            sync |= SYNC_VERTEX_SHADING;
        }
        if stages & S_PIXEL != 0 {
            sync |= SYNC_PIXEL_SHADING;
        }
    }
    if stages & S_INDIRECT != 0 {
        sync |= SYNC_EXECUTE_INDIRECT;
    }
    if stages & S_COPY != 0 {
        sync |= SYNC_COPY;
    }
    sync
}

fn encode_d3d12_access_before(mut mb: u8, stages: u8) -> (u32, u8) {
    if stages & S_ALL == 0 {
        // Drop access bits whose producer stage was narrowed away by `dirty`.
        if stages & S_COPY == 0 {
            mb &= !MB_COPY_DEST;
        }
        if stages & (S_VERTEX | S_PIXEL | S_DRAW_FIXED) == 0 {
            mb &= !MB_RT_DS;
        }
        if stages & (S_COMPUTE | S_VERTEX | S_PIXEL | S_DRAW_FIXED) == 0 {
            mb &= !MB_UAV;
        }
    }
    if mb & MB_COMMON != 0 {
        return (ACCESS_COMMON, stages);
    }
    let mut acc = 0u32;
    let mut adj_stages = stages;
    if mb & MB_UAV != 0 {
        acc |= ACCESS_UNORDERED_ACCESS;
    }
    if mb & MB_COPY_DEST != 0 {
        acc |= ACCESS_COPY_DEST;
    }
    if mb & MB_RT_DS != 0 {
        acc |= ACCESS_RENDER_TARGET | ACCESS_DEPTH_STENCIL_WRITE;
        if adj_stages & S_ALL == 0 {
            adj_stages |= S_DRAW_FIXED;
        }
    }
    if acc == 0 {
        if stages & (S_COMPUTE | S_VERTEX | S_PIXEL | S_DRAW_FIXED) != 0 {
            acc = ACCESS_UNORDERED_ACCESS;
        } else if stages & S_COPY != 0 {
            acc = ACCESS_COPY_DEST;
        } else {
            acc = ACCESS_COMMON;
        }
    }
    (acc, adj_stages)
}

fn encode_d3d12_access_after(ma: u16, stages: u8) -> u32 {
    if stages == 0 || ma == 0 {
        return ACCESS_NO_ACCESS;
    }
    if ma & MA_COMMON != 0 {
        return ACCESS_COMMON;
    }
    let mut acc = 0u32;
    if ma & MA_SRV != 0 {
        acc |= ACCESS_SHADER_RESOURCE;
    }
    if ma & MA_CBV != 0 {
        acc |= ACCESS_CONSTANT_BUFFER;
    }
    if ma & MA_VB != 0 {
        acc |= ACCESS_VERTEX_BUFFER;
    }
    if ma & MA_IB != 0 {
        acc |= ACCESS_INDEX_BUFFER;
    }
    if ma & MA_INDIRECT != 0 {
        acc |= ACCESS_INDIRECT_ARGUMENT;
    }
    if ma & MA_UAV != 0 {
        acc |= ACCESS_UNORDERED_ACCESS;
    }
    if ma & MA_COPY_SRC != 0 {
        acc |= ACCESS_COPY_SOURCE;
    }
    if ma & MA_COPY_DST != 0 {
        acc |= ACCESS_COPY_DEST;
    }
    if acc == 0 { ACCESS_NO_ACCESS } else { acc }
}

/// Plans the optimized Enhanced Barrier for a title `Barrier()` call.
///
/// Called only when `VICTORY_BARRIER_OPT=1` (i.e. `opts.any()` is true) and
/// the host device supports Enhanced Barriers (`precise()` is true).
pub(crate) fn plan_barrier(asked: Asked, opts: OptFlags, dirty: &DirtyTracker) -> BarrierPlan {
    if asked.is_noop() {
        return BarrierPlan::Skip { elided: false };
    }
    if !opts.narrow && !asked.named() {
        return BarrierPlan::LegacyUav;
    }

    let mut mem_before = asked.mem_before();
    let mut mem_after = asked.mem_after();
    let mut mem_acc_before = asked.mem_access_before();
    let mut mem_acc_after = asked.mem_access_after();
    let mut war_before = asked.war_before();
    let mut war_after = asked.war_after();

    // If WAR optimization is disabled, fold WAR into a full UAV memory barrier.
    if !opts.war && war_before != 0 {
        mem_before |= war_before;
        mem_after |= war_after;
        mem_acc_before |= MB_UAV;
        mem_acc_after |= MA_UAV;
        war_before = 0;
        war_after = 0;
    }

    // If narrowing is disabled, use legacy coarse shader stages and UAV accesses.
    if !opts.narrow {
        let widen_stage = |s: u8| {
            let mut out = 0u8;
            if s & (S_COMPUTE | S_INDIRECT) != 0 {
                out |= S_COMPUTE;
            }
            if s & (S_VERTEX | S_PIXEL | S_DRAW_FIXED) != 0 {
                out |= S_VERTEX | S_PIXEL;
            }
            if s & (S_COPY | S_ALL) != 0 {
                out |= S_ALL;
            }
            out
        };
        if mem_before != 0 {
            mem_before = widen_stage(mem_before);
            mem_after = S_COMPUTE | S_VERTEX | S_PIXEL;
            mem_acc_before = MB_UAV;
            mem_acc_after = MA_UAV;
        }
        if war_before != 0 {
            war_before = widen_stage(war_before);
            war_after = S_COMPUTE | S_VERTEX | S_PIXEL;
        }
    }

    let orig_mem_before = mem_before;
    let orig_war_before = war_before;
    let mut dirty_narrowed = false;

    if opts.dirty {
        let state = dirty.0.load(Ordering::Relaxed);
        if mem_before != 0 {
            let dirty_w = DirtyTracker::dirty_producers_for_writes(state, mem_after, mem_acc_after);
            mem_before = DirtyTracker::intersect_stages(mem_before, dirty_w);
            if mem_before != orig_mem_before {
                dirty_narrowed = true;
            }
        }
        if war_before != 0 {
            let dirty_r = DirtyTracker::dirty_producers_for_reads(state, war_after);
            war_before = DirtyTracker::intersect_stages(war_before, dirty_r);
            if war_before != orig_war_before {
                dirty_narrowed = true;
            }
        }
        if mem_before == 0 && war_before == 0 {
            return BarrierPlan::Skip { elided: true };
        }
    }

    let legacy_before_sync = {
        let mut s = 0u32;
        let st = asked.stages();
        if st & COMPUTE != 0 {
            s |= SYNC_COMPUTE_SHADING;
        }
        if st & DRAWS != 0 {
            s |= SYNC_VERTEX_SHADING | SYNC_PIXEL_SHADING;
        }
        s
    };

    // Case 1: Pure WAR execution-only barrier.
    if mem_before == 0 && war_before != 0 {
        let emit_before = war_before;
        let emit_after = if opts.narrow {
            war_after
        } else {
            S_COMPUTE | S_VERTEX | S_PIXEL
        };
        if emit_after == 0 {
            return BarrierPlan::Skip { elided: false };
        }
        let sync_before = stages_to_d3d12_sync(emit_before);
        let sync_after = if opts.narrow {
            stages_to_d3d12_sync(emit_after)
        } else {
            SYNC_ALL_SHADING
        };
        if opts.dirty {
            dirty.clear_reads(emit_before, emit_after);
        }
        return BarrierPlan::Global(GlobalSpec {
            sync_before,
            sync_after,
            access_before: ACCESS_NO_ACCESS,
            access_after: ACCESS_NO_ACCESS,
            war_exec: true,
            narrowed_before: dirty_narrowed
                || (opts.narrow && sync_before != legacy_before_sync && asked.named()),
            narrowed_after: opts.narrow && sync_after != SYNC_ALL_SHADING,
            uav_null_elim: opts.narrow && asked.had_unnamed(),
        });
    }

    // Case 2: Memory barrier (RAW / WAW / COMMON), optionally merged with WAR.
    let emit_before_raw = mem_before | war_before;
    let emit_after = if opts.narrow {
        mem_after | war_after
    } else {
        S_COMPUTE | S_VERTEX | S_PIXEL
    };
    let (access_before, emit_before) = if opts.narrow {
        encode_d3d12_access_before(mem_acc_before, emit_before_raw)
    } else {
        (ACCESS_UNORDERED_ACCESS, emit_before_raw)
    };
    let access_after = if opts.narrow {
        encode_d3d12_access_after(mem_acc_after, emit_after)
    } else {
        ACCESS_UNORDERED_ACCESS
    };
    let sync_before = stages_to_d3d12_sync(emit_before);
    let sync_after = if opts.narrow {
        stages_to_d3d12_sync(emit_after)
    } else {
        SYNC_ALL_SHADING
    };
    if sync_before == SYNC_NONE {
        return BarrierPlan::Skip { elided: false };
    }
    if opts.dirty {
        dirty.clear_reads(emit_before, emit_after);
        dirty.clear_writes(mem_before, mem_after, mem_acc_before, mem_acc_after);
    }
    BarrierPlan::Global(GlobalSpec {
        sync_before,
        sync_after,
        access_before,
        access_after,
        war_exec: false,
        narrowed_before: dirty_narrowed
            || (opts.narrow && sync_before != legacy_before_sync && asked.named()),
        narrowed_after: opts.narrow
            && (sync_after != SYNC_ALL_SHADING || access_after != ACCESS_UNORDERED_ACCESS),
        uav_null_elim: opts.narrow && asked.had_unnamed(),
    })
}

/// All stage bits in `S_*` encoding, used to widen a `DIRTY_*` producer mask
/// back to an `S_*` sync mask via [`DirtyTracker::intersect_stages`].
const S_ALL_STAGES: u8 = S_COMPUTE | S_VERTEX | S_PIXEL | S_DRAW_FIXED | S_INDIRECT | S_COPY;

/// Plan the (narrowed / elided) barrier that must precede a placed buffer copy
/// (`place_copy` / `place_source`), or `None` to elide it entirely (C6a.5).
///
/// `need_war` is true for `place_copy` (the destination is a guest buffer that
/// prior stages may have read) and false for `place_source` (the `between`
/// scratch buffer is freshly allocated and the source is only read — RAR is not
/// a hazard).
///
/// Only the `DIRTY_COPY` consumer slots are ever cleared; every non-`COPY`
/// consumer slot (compute, draws, indirect, RT/DS) is left untouched.
#[cfg(windows)]
pub(crate) fn plan_place_pre_copy(
    dirty: &DirtyTracker,
    need_war: bool,
    opts: OptFlags,
) -> Option<D3D12_GLOBAL_BARRIER> {
    let state = dirty.0.load(Ordering::Relaxed);
    let (dirty_w, dirty_r) = if opts.dirty {
        (
            DirtyTracker::dirty_producers_for_writes(state, S_COPY, MA_COPY_SRC | MA_COPY_DST),
            if need_war {
                DirtyTracker::dirty_producers_for_reads(state, S_COPY)
            } else {
                0
            },
        )
    } else {
        (DIRTY_WRITERS, if need_war { DIRTY_READERS } else { 0 })
    };
    // Case 0: nothing dirty for the copy consumer -> elide.
    if dirty_w == 0 && dirty_r == 0 {
        return None;
    }
    let copy_after_stages: u8 = S_COPY;
    let copy_after_acc: u16 = MA_COPY_SRC | MA_COPY_DST;
    let barrier = if dirty_w == 0 {
        // Case 1: pure WAR (execution-only; the copy overwrites what readers read).
        let war_stages = DirtyTracker::intersect_stages(S_ALL_STAGES, dirty_r);
        let sync_before = stages_to_d3d12_sync(war_stages);
        let (access_before, access_after) = if opts.war {
            (ACCESS_NO_ACCESS, ACCESS_NO_ACCESS)
        } else {
            let ab = if sync_before == SYNC_ALL {
                ACCESS_COMMON
            } else {
                ACCESS_NO_ACCESS
            };
            (ab, ACCESS_COPY_SOURCE | ACCESS_COPY_DEST)
        };
        dirty.clear_reads(war_stages, copy_after_stages);
        D3D12_GLOBAL_BARRIER {
            SyncBefore: D3D12_BARRIER_SYNC(sync_before as i32),
            SyncAfter: D3D12_BARRIER_SYNC_COPY,
            AccessBefore: D3D12_BARRIER_ACCESS(access_before as i32),
            AccessAfter: D3D12_BARRIER_ACCESS(access_after as i32),
        }
    } else {
        // Case 2: RAW / WAW (+ optional WAR) — flush the dirty writers first.
        let emit_before = DirtyTracker::intersect_stages(S_ALL_STAGES, dirty_w)
            | DirtyTracker::intersect_stages(S_ALL_STAGES, dirty_r);
        let sync_before = stages_to_d3d12_sync(emit_before);
        // Full write-access request; `encode_d3d12_access_before` drops bits whose
        // producer stage is absent from `emit_before`, keeping per-stage
        // compatibility (UAV for compute/draw, COPY_DEST for copy, RT/DS for draw).
        let all_write_acc: u8 = MB_UAV | MB_COPY_DEST | MB_RT_DS;
        let (access_before, _adj) = encode_d3d12_access_before(all_write_acc, emit_before);
        dirty.clear_reads(emit_before, copy_after_stages);
        dirty.clear_writes(emit_before, copy_after_stages, all_write_acc, copy_after_acc);
        D3D12_GLOBAL_BARRIER {
            SyncBefore: D3D12_BARRIER_SYNC(sync_before as i32),
            SyncAfter: D3D12_BARRIER_SYNC_COPY,
            AccessBefore: D3D12_BARRIER_ACCESS(access_before as i32),
            AccessAfter: D3D12_BARRIER_ACCESS((ACCESS_COPY_SOURCE | ACCESS_COPY_DEST) as i32),
        }
    };
    Some(barrier)
}

/// Constant barrier for the `place_copy` alias split (`src -> between`, then
/// `between -> dst`): the second copy must wait for the first's write.
#[cfg(windows)]
pub(crate) fn place_mid_copy_barrier() -> D3D12_GLOBAL_BARRIER {
    D3D12_GLOBAL_BARRIER {
        SyncBefore: D3D12_BARRIER_SYNC_COPY,
        SyncAfter: D3D12_BARRIER_SYNC_COPY,
        AccessBefore: D3D12_BARRIER_ACCESS_COPY_DEST,
        AccessAfter: D3D12_BARRIER_ACCESS_COPY_SOURCE | D3D12_BARRIER_ACCESS_COPY_DEST,
    }
}

/// Constant barrier for `place_source`: the only consumer of the freshly
/// allocated `between` buffer is the immediately following `CopyTextureRegion`.
#[cfg(windows)]
pub(crate) fn place_post_source_barrier() -> D3D12_GLOBAL_BARRIER {
    D3D12_GLOBAL_BARRIER {
        SyncBefore: D3D12_BARRIER_SYNC_COPY,
        SyncAfter: D3D12_BARRIER_SYNC_COPY,
        AccessBefore: D3D12_BARRIER_ACCESS_COPY_DEST,
        AccessAfter: D3D12_BARRIER_ACCESS_COPY_SOURCE,
    }
}

/// Narrowed post-copy barrier for `place_copy`: strictly buffer-only. It never
/// flushes PS/CS/VS/RT/DS and never invalidates RT/DS caches.
///
/// Clears `DIRTY_COPY` from every buffer-capable consumer slot while preserving
/// any pre-existing `DIRTY_COPY` on the draw-UAV (RT/DS) consumer slot.
#[cfg(windows)]
pub(crate) fn plan_place_post_copy(dirty: &DirtyTracker) -> D3D12_GLOBAL_BARRIER {
    // Write consumer slots to clear: COMPUTE_SRV(0), COMPUTE_UAV(4), DRAWS_SRV(8),
    // INDIRECT(16), COPY(20) — preserving DRAWS_UAV(12) (the RT/DS draw slot).
    // Read consumer slots to clear: COMPUTE(24), INDIRECT(32), COPY(36) —
    // preserving DRAWS(28).
    const COPY_BIT: u64 = 0x8; // DIRTY_COPY is the high bit of each nibble.
    let mut clear = 0u64;
    for shift in [0u32, 4, 8, 16, 20] {
        clear |= COPY_BIT << shift;
    }
    for shift in [24u32, 32, 36] {
        clear |= COPY_BIT << shift;
    }
    dirty.0.fetch_and(!clear, Ordering::Relaxed);

    let sync_after = D3D12_BARRIER_SYNC_ALL_SHADING
        | D3D12_BARRIER_SYNC_INDEX_INPUT
        | D3D12_BARRIER_SYNC_EXECUTE_INDIRECT
        | D3D12_BARRIER_SYNC_COPY
        | D3D12_BARRIER_SYNC_CLEAR_UNORDERED_ACCESS_VIEW;
    let access_after = D3D12_BARRIER_ACCESS_VERTEX_BUFFER
        | D3D12_BARRIER_ACCESS_CONSTANT_BUFFER
        | D3D12_BARRIER_ACCESS_INDEX_BUFFER
        | D3D12_BARRIER_ACCESS_SHADER_RESOURCE
        | D3D12_BARRIER_ACCESS_UNORDERED_ACCESS
        | D3D12_BARRIER_ACCESS_INDIRECT_ARGUMENT
        | D3D12_BARRIER_ACCESS_COPY_SOURCE
        | D3D12_BARRIER_ACCESS_COPY_DEST;
    D3D12_GLOBAL_BARRIER {
        SyncBefore: D3D12_BARRIER_SYNC_COPY,
        SyncAfter: sync_after,
        AccessBefore: D3D12_BARRIER_ACCESS_COPY_DEST,
        AccessAfter: access_after,
    }
}

#[cfg(windows)]
fn options12() -> (bool, bool) {
    static CAPS: OnceLock<(bool, bool)> = OnceLock::new();
    *CAPS.get_or_init(|| {
        let Some(host) = crate::host::host() else {
            return (false, false);
        };
        let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS12::default();
        let known = unsafe {
            host.device.CheckFeatureSupport(
                D3D12_FEATURE_D3D12_OPTIONS12,
                (&raw mut options).cast(),
                size_of::<D3D12_FEATURE_DATA_D3D12_OPTIONS12>() as u32,
            )
        };
        if known.is_ok() {
            (
                options.EnhancedBarriersSupported.as_bool(),
                options.RelaxedFormatCastingSupported.as_bool(),
            )
        } else {
            (false, false)
        }
    })
}

#[cfg(windows)]
pub(crate) fn precise() -> bool {
    options12().0
}

#[cfg(windows)]
pub(crate) fn relaxed_format_casting() -> bool {
    options12().1
}

#[cfg(windows)]
pub(crate) fn after(stages: u8) -> D3D12_GLOBAL_BARRIER {
    let mut before = 0;
    if stages & COMPUTE != 0 {
        before |= D3D12_BARRIER_SYNC_COMPUTE_SHADING.0;
    }
    if stages & DRAWS != 0 {
        before |= D3D12_BARRIER_SYNC_VERTEX_SHADING.0 | D3D12_BARRIER_SYNC_PIXEL_SHADING.0;
    }
    D3D12_GLOBAL_BARRIER {
        SyncBefore: D3D12_BARRIER_SYNC(before),
        SyncAfter: D3D12_BARRIER_SYNC_ALL_SHADING,
        AccessBefore: D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
        AccessAfter: D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
    }
}

#[cfg(windows)]
pub(crate) const CLAMPED: D3D12_GLOBAL_BARRIER = D3D12_GLOBAL_BARRIER {
    SyncBefore: D3D12_BARRIER_SYNC_COMPUTE_SHADING,
    SyncAfter: D3D12_BARRIER_SYNC_EXECUTE_INDIRECT,
    AccessBefore: D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
    AccessAfter: D3D12_BARRIER_ACCESS_INDIRECT_ARGUMENT,
};

#[cfg(windows)]
pub(crate) unsafe fn record(list: &ID3D12GraphicsCommandList7, barrier: &D3D12_GLOBAL_BARRIER) {
    #[cfg(feature = "diagnostics")]
    let _sample = crate::host::rtstamps::sample(|| list, "port: named barrier");
    unsafe {
        list.Barrier(&[D3D12_BARRIER_GROUP {
            Type: D3D12_BARRIER_TYPE_GLOBAL,
            NumBarriers: 1,
            Anonymous: D3D12_BARRIER_GROUP_0 {
                pGlobalBarriers: barrier,
            },
        }]);
    }
}

// Always-available telemetry for VICTORY_BARRIER_STATS=1 (works in release builds
// and even when VICTORY_LOG=off).
// Indices:
//   0: total title enhanced barrier calls
//   1: emitted enhanced barriers
//   2: noop enhanced barriers (already skipped in baseline)
//   3: WAR execution-only barriers emitted
//   4: narrowed SyncBefore count
//   5: narrowed SyncAfter/AccessAfter count
//   6: elided redundant barriers (by dirty)
//   7: wildcard UAV(NULL) eliminated
//   8: rec.rs ResourceBarrier calls asked
//   9: rec.rs ResourceBarrier calls emitted
//  10: rec.rs adjacent duplicate UAV/global barriers deduplicated
//  11: place.rs joined-part wait_for_all barriers
//  12: place.rs C6a.5 pre-copy barriers emitted
//  13: place.rs C6a.5 pre-copy barriers elided
//  14: place.rs C6a.5 mid-copy (alias split) barriers emitted
//  15: place.rs C6a.5 post-copy barriers emitted
//  16: place.rs C6a.5 post-source barriers emitted
static OPT_STATS: [AtomicU64; 17] = [const { AtomicU64::new(0) }; 17];
static STATS_FRAMES: AtomicU64 = AtomicU64::new(0);

#[inline]
pub(crate) fn record_baseline_group(skipped: bool) {
    if !stats_enabled() {
        return;
    }
    OPT_STATS[0].fetch_add(1, Ordering::Relaxed);
    if skipped {
        OPT_STATS[2].fetch_add(1, Ordering::Relaxed);
    } else {
        OPT_STATS[1].fetch_add(1, Ordering::Relaxed);
    }
}

#[inline]
pub(crate) fn record_plan(plan: &BarrierPlan) {
    if !stats_enabled() {
        return;
    }
    OPT_STATS[0].fetch_add(1, Ordering::Relaxed);
    match plan {
        BarrierPlan::Skip { elided: true } => {
            OPT_STATS[6].fetch_add(1, Ordering::Relaxed);
        }
        BarrierPlan::Skip { elided: false } => {
            OPT_STATS[2].fetch_add(1, Ordering::Relaxed);
        }
        BarrierPlan::LegacyUav => {
            OPT_STATS[1].fetch_add(1, Ordering::Relaxed);
        }
        BarrierPlan::Global(spec) => {
            OPT_STATS[1].fetch_add(1, Ordering::Relaxed);
            if spec.war_exec {
                OPT_STATS[3].fetch_add(1, Ordering::Relaxed);
            }
            if spec.narrowed_before {
                OPT_STATS[4].fetch_add(1, Ordering::Relaxed);
            }
            if spec.narrowed_after {
                OPT_STATS[5].fetch_add(1, Ordering::Relaxed);
            }
            if spec.uav_null_elim {
                OPT_STATS[7].fetch_add(1, Ordering::Relaxed);
            }
        }
    }
}

#[cfg(windows)]
#[inline]
pub(crate) fn record_rec_asked() {
    if stats_enabled() {
        OPT_STATS[8].fetch_add(1, Ordering::Relaxed);
    }
}

#[cfg(windows)]
#[inline]
pub(crate) fn record_rec_emitted() {
    if stats_enabled() {
        OPT_STATS[9].fetch_add(1, Ordering::Relaxed);
    }
}

#[cfg(windows)]
#[inline]
pub(crate) fn record_rec_dedup(count: u64) {
    if count > 0 && stats_enabled() {
        OPT_STATS[10].fetch_add(count, Ordering::Relaxed);
    }
}

#[cfg(windows)]
#[inline]
pub(crate) fn record_place_joined() {
    if stats_enabled() {
        OPT_STATS[11].fetch_add(1, Ordering::Relaxed);
    }
}

#[cfg(windows)]
#[inline]
pub(crate) fn record_place_pre_emit() {
    if stats_enabled() {
        OPT_STATS[12].fetch_add(1, Ordering::Relaxed);
    }
}

#[cfg(windows)]
#[inline]
pub(crate) fn record_place_pre_elide() {
    if stats_enabled() {
        OPT_STATS[13].fetch_add(1, Ordering::Relaxed);
    }
}

#[cfg(windows)]
#[inline]
pub(crate) fn record_place_mid() {
    if stats_enabled() {
        OPT_STATS[14].fetch_add(1, Ordering::Relaxed);
    }
}

#[cfg(windows)]
#[inline]
pub(crate) fn record_place_post_copy() {
    if stats_enabled() {
        OPT_STATS[15].fetch_add(1, Ordering::Relaxed);
    }
}

#[cfg(windows)]
#[inline]
pub(crate) fn record_place_post_src() {
    if stats_enabled() {
        OPT_STATS[16].fetch_add(1, Ordering::Relaxed);
    }
}

#[cfg(windows)]
pub(crate) fn barrier_opt_line(frames: f64, emit: bool) {
    if !stats_enabled() {
        return;
    }
    let acc = STATS_FRAMES.fetch_add(frames.round() as u64, Ordering::Relaxed)
        + frames.round() as u64;
    if !emit || acc == 0 {
        return;
    }
    let f = STATS_FRAMES.swap(0, Ordering::Relaxed) as f64;
    if f <= 0.0 {
        return;
    }
    let c = OPT_STATS.each_ref().map(|a| a.swap(0, Ordering::Relaxed) as f64 / f);
    let line = format!(
        "mode={} total={:.1} emitted={:.1} noop={:.1} war_exec={:.1} narrow_before={:.1} narrow_after={:.1} elided={:.1} uav_null_elim={:.1} rec={:.1}->{:.1}(dedup={:.1}) place_joined={:.1} place_opt=pre:{:.1}(elide={:.1}) mid:{:.1} post_copy:{:.1} post_src:{:.1}",
        opt_flags().format(),
        c[0],
        c[1],
        c[2],
        c[3],
        c[4],
        c[5],
        c[6],
        c[7],
        c[8],
        c[9],
        c[10],
        c[11],
        c[12],
        c[13],
        c[14],
        c[15],
        c[16],
    );
    if tracing::enabled!(tracing::Level::INFO) {
        tracing::info!("[barrier-opt] {line}");
    } else {
        eprintln!("[barrier-opt] {line}");
    }
}

#[cfg(all(windows, feature = "diagnostics"))]
#[derive(Clone, Copy)]
pub(crate) enum Count {
    Groups,
    GroupsNothing,
    GroupsCompute,
    GroupsDraws,
    GroupsUnnamed,
    Syncs,
    ClampsAfterWait,
    ClampsAsRecorded,
    GroupsTextureScoped,
    TextureTransitions,
    TextureUavs,
    TextureFallbacks,
    BufferGlobals,
}

#[cfg(all(windows, feature = "diagnostics"))]
static COUNTS: [AtomicU64; 13] = [const { AtomicU64::new(0) }; 13];

#[cfg(all(windows, feature = "diagnostics"))]
pub(crate) fn count(what: Count) {
    COUNTS[what as usize].fetch_add(1, Ordering::Relaxed);
}

#[cfg(all(windows, feature = "diagnostics"))]
pub(crate) fn add(what: Count, n: u64) {
    COUNTS[what as usize].fetch_add(n, std::sync::atomic::Ordering::Relaxed);
}

#[cfg(all(windows, feature = "diagnostics"))]
pub(crate) fn count_groups(asked: Asked, precise: bool, has_texture_barriers: bool) {
    count(Count::Groups);
    if asked.stages() == 0 && asked.named() && has_texture_barriers {
        count(Count::GroupsTextureScoped);
        return;
    }
    count(match (precise && asked.named(), asked.stages()) {
        (false, _) => Count::GroupsUnnamed,
        (true, 0) => Count::GroupsNothing,
        (true, COMPUTE) => Count::GroupsCompute,
        (true, _) => Count::GroupsDraws,
    });
}

#[cfg(all(windows, feature = "diagnostics"))]
static SEEN: std::sync::Mutex<Option<std::collections::HashMap<(u32, Scope), u64>>> =
    std::sync::Mutex::new(None);

#[cfg(all(windows, feature = "diagnostics"))]
fn seen(kind: u32, scope: Scope) {
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    let seen = seen.get_or_insert_default();
    if seen.len() < 256 || seen.contains_key(&(kind, scope)) {
        *seen.entry((kind, scope)).or_default() += 1;
    }
}

#[cfg(all(windows, feature = "diagnostics"))]
pub(crate) fn line(frames: f64) {
    let c = COUNTS
        .each_ref()
        .map(|c| c.swap(0, Ordering::Relaxed) as f64 / frames);
    if c.iter().all(|&v| v == 0.0) {
        return;
    }
    tracing::info!(
        "waits per frame (precise {}): {:.0} barrier group calls of the title ({:.0} wait for nothing, {:.0} for compute, {:.0} for draws too, {:.0} for every shader, {:.0} texture-scoped only), {:.0} pipeline syncs; clamp passes: {:.0} after a wait of their own, {:.0} as recorded",
        precise(),
        c[0],
        c[1],
        c[2],
        c[3],
        c[4],
        c[8],
        c[5],
        c[6],
        c[7]
    );
    if texture_barriers_on() || c[8..].iter().any(|&v| v > 0.0) {
        tracing::info!(
            "texture barriers per frame: {:.0} transitions, {:.0} resource UAVs, {:.0} fallbacks; {:.0} buffer global barriers",
            c[9],
            c[10],
            c[11],
            c[12]
        );
    }
    let mut seen: Vec<_> = SEEN
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take()
        .unwrap_or_default()
        .into_iter()
        .collect();
    seen.sort_by_key(|&(shape, count)| {
        (
            std::cmp::Reverse(count),
            shape.0,
            shape.1.sync_before,
            shape.1.access_before,
        )
    });
    let top: Vec<String> = seen
        .iter()
        .take(24)
        .map(|((kind, s), count)| {
            format!(
                "{:.1}x {}{:#x}/{:#x}>{:#x}/{:#x}={}",
                *count as f64 / frames,
                ["global ", "texture ", "buffer "]
                    .get(*kind as usize)
                    .copied()
                    .unwrap_or("? "),
                s.sync_before,
                s.access_before,
                s.sync_after,
                s.access_after,
                waited(*kind, *s)
            )
        })
        .collect();
    tracing::info!(
        "the title's barriers per frame, sync/access before>after=stages waited for: {}",
        top.join("; ")
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn buf(sync_before: u32, access_before: u32, sync_after: u32, access_after: u32) -> (u32, Scope) {
        (
            BUFFER,
            Scope {
                sync_before,
                sync_after,
                access_before,
                access_after,
            },
        )
    }

    fn tex(sync_before: u32, access_before: u32, sync_after: u32, access_after: u32) -> (u32, Scope) {
        (
            TEXTURE,
            Scope {
                sync_before,
                sync_after,
                access_before,
                access_after,
            },
        )
    }

    #[test]
    fn default_opt_off_and_mask_parsing() {
        assert_eq!(OptFlags::NONE.any(), false);
        assert_eq!(OptFlags::NONE.format(), "off");
        assert_eq!(
            OptFlags::parse_mask("war,narrow"),
            OptFlags {
                war: true,
                narrow: true,
                dirty: false,
                join: false,
                place: false
            }
        );
        assert_eq!(
            OptFlags::parse_mask("war,narrow,dirty"),
            OptFlags {
                war: true,
                narrow: true,
                dirty: true,
                join: false,
                place: false
            }
        );
        assert_eq!(OptFlags::parse_mask("all"), OptFlags::ALL);
        // C6a parity: the explicit 4-flag mask leaves `place` off.
        let c6a = OptFlags::parse_mask("war,narrow,dirty,join");
        assert_eq!(c6a.place, false);
        assert_ne!(c6a, OptFlags::ALL);
        assert_eq!(OptFlags::ALL.place, true);
    }

    #[test]
    fn legacy_parity_bits_and_word_roundtrip() {
        let cs_uav_srv = Asked::from_scopes(&[buf(
            SYNC_COMPUTE_SHADING,
            ACCESS_UNORDERED_ACCESS,
            SYNC_COMPUTE_SHADING,
            ACCESS_SHADER_RESOURCE,
        )]);
        assert_eq!(cs_uav_srv.stages(), COMPUTE);
        assert!(cs_uav_srv.named());
        assert_eq!(Asked::from_word(cs_uav_srv.word()), cs_uav_srv);

        let all_shading = Asked::from_scopes(&[buf(
            SYNC_ALL_SHADING,
            ACCESS_SHADER_RESOURCE,
            SYNC_COMPUTE_SHADING,
            ACCESS_UNORDERED_ACCESS,
        )]);
        assert_eq!(all_shading.stages(), SHADERS);
        assert!(all_shading.named());
        assert_eq!(Asked::from_word(all_shading.word()), all_shading);

        let copy_unnamed = Asked::from_scopes(&[buf(
            SYNC_COPY,
            ACCESS_COPY_DEST,
            SYNC_ALL_SHADING,
            ACCESS_SHADER_RESOURCE,
        )]);
        assert_eq!(copy_unnamed.stages(), SHADERS);
        assert!(!copy_unnamed.named());
        assert!(copy_unnamed.had_unnamed());
        assert_eq!(Asked::from_word(copy_unnamed.word()), copy_unnamed);

        // Non-UAV texture barrier remains a no-op as in a15_all.
        let rt_to_srv = Asked::from_scopes(&[tex(
            SYNC_RENDER_TARGET,
            ACCESS_RENDER_TARGET,
            SYNC_PIXEL_SHADING,
            ACCESS_SHADER_RESOURCE,
        )]);
        assert_eq!(rt_to_srv.stages(), 0);
        assert!(rt_to_srv.is_noop());
    }

    #[test]
    fn war_exec_only_and_rejects_common_or_write_bits() {
        let dirty = DirtyTracker::new();
        let war_narrow = OptFlags {
            war: true,
            narrow: true,
            dirty: false,
            join: false,
            place: false,
        };

        // Pure WAR: buf SRV -> UAV
        let srv_to_uav = Asked::from_scopes(&[buf(
            SYNC_ALL_SHADING,
            ACCESS_SHADER_RESOURCE,
            SYNC_COMPUTE_SHADING,
            ACCESS_UNORDERED_ACCESS,
        )]);
        let plan = plan_barrier(srv_to_uav, war_narrow, &dirty);
        assert_eq!(
            plan,
            BarrierPlan::Global(GlobalSpec {
                sync_before: SYNC_COMPUTE_SHADING | SYNC_VERTEX_SHADING | SYNC_PIXEL_SHADING,
                sync_after: SYNC_COMPUTE_SHADING,
                access_before: ACCESS_NO_ACCESS,
                access_after: ACCESS_NO_ACCESS,
                war_exec: true,
                narrowed_before: false,
                narrowed_after: true,
                uav_null_elim: false,
            })
        );

        // Pure WAR: tex SRV -> UAV
        let tex_srv_uav = Asked::from_scopes(&[tex(
            SYNC_ALL_SHADING,
            ACCESS_SHADER_RESOURCE,
            SYNC_COMPUTE_SHADING,
            ACCESS_UNORDERED_ACCESS,
        )]);
        match plan_barrier(tex_srv_uav, war_narrow, &dirty) {
            BarrierPlan::Global(spec) => {
                assert!(spec.war_exec);
                assert_eq!(spec.access_before, ACCESS_NO_ACCESS);
                assert_eq!(spec.access_after, ACCESS_NO_ACCESS);
            }
            other => panic!("expected WAR Global, got {other:?}"),
        }

        // Pure WAR: buf INDIRECT -> UAV
        let ind_to_uav = Asked::from_scopes(&[buf(
            SYNC_EXECUTE_INDIRECT,
            ACCESS_INDIRECT_ARGUMENT,
            SYNC_COMPUTE_SHADING,
            ACCESS_UNORDERED_ACCESS,
        )]);
        assert_eq!(
            plan_barrier(ind_to_uav, war_narrow, &dirty),
            BarrierPlan::Global(GlobalSpec {
                sync_before: SYNC_EXECUTE_INDIRECT,
                sync_after: SYNC_COMPUTE_SHADING,
                access_before: ACCESS_NO_ACCESS,
                access_after: ACCESS_NO_ACCESS,
                war_exec: true,
                narrowed_before: true,
                narrowed_after: true,
                uav_null_elim: false,
            })
        );

        // STRICT REJECTION: AccessBefore == COMMON (0) must NOT be WAR!
        let common_to_uav = Asked::from_scopes(&[buf(
            SYNC_COMPUTE_SHADING,
            ACCESS_COMMON,
            SYNC_COMPUTE_SHADING,
            ACCESS_UNORDERED_ACCESS,
        )]);
        match plan_barrier(common_to_uav, war_narrow, &dirty) {
            BarrierPlan::Global(spec) => {
                assert!(!spec.war_exec);
                assert_eq!(spec.access_before, ACCESS_COMMON);
                assert_eq!(spec.access_after, ACCESS_UNORDERED_ACCESS);
            }
            other => panic!("expected memory Global for COMMON, got {other:?}"),
        }

        // STRICT REJECTION: write bit mixed with read bit (SRV | UAV -> UAV) must NOT be WAR!
        let mixed_write = Asked::from_scopes(&[buf(
            SYNC_COMPUTE_SHADING,
            ACCESS_SHADER_RESOURCE | ACCESS_UNORDERED_ACCESS,
            SYNC_COMPUTE_SHADING,
            ACCESS_UNORDERED_ACCESS,
        )]);
        match plan_barrier(mixed_write, war_narrow, &dirty) {
            BarrierPlan::Global(spec) => {
                assert!(!spec.war_exec);
                assert_eq!(spec.access_before, ACCESS_UNORDERED_ACCESS);
                assert_eq!(spec.access_after, ACCESS_UNORDERED_ACCESS);
            }
            other => panic!("expected memory Global for write bit, got {other:?}"),
        }

        // STRICT REJECTION: COPY_DEST -> UAV must NOT be WAR!
        let copy_dst_uav = Asked::from_scopes(&[buf(
            SYNC_COPY,
            ACCESS_COPY_DEST,
            SYNC_COMPUTE_SHADING,
            ACCESS_UNORDERED_ACCESS,
        )]);
        match plan_barrier(copy_dst_uav, war_narrow, &dirty) {
            BarrierPlan::Global(spec) => {
                assert!(!spec.war_exec);
                assert_eq!(spec.sync_before, SYNC_COPY);
                assert_eq!(spec.sync_after, SYNC_COMPUTE_SHADING);
                assert_eq!(spec.access_before, ACCESS_COPY_DEST);
                assert_eq!(spec.access_after, ACCESS_UNORDERED_ACCESS);
                assert!(spec.uav_null_elim);
            }
            other => panic!("expected memory Global for COPY_DEST, got {other:?}"),
        }
    }

    #[test]
    fn narrow_sync_after_access_after_and_eliminate_uav_null() {
        let dirty = DirtyTracker::new();
        let war_narrow = OptFlags {
            war: true,
            narrow: true,
            dirty: false,
            join: false,
            place: false,
        };

        // RAW: UAV -> SRV (COMPUTE -> COMPUTE)
        let raw_cs = Asked::from_scopes(&[buf(
            SYNC_COMPUTE_SHADING,
            ACCESS_UNORDERED_ACCESS,
            SYNC_COMPUTE_SHADING,
            ACCESS_SHADER_RESOURCE,
        )]);
        assert_eq!(
            plan_barrier(raw_cs, war_narrow, &dirty),
            BarrierPlan::Global(GlobalSpec {
                sync_before: SYNC_COMPUTE_SHADING,
                sync_after: SYNC_COMPUTE_SHADING,
                access_before: ACCESS_UNORDERED_ACCESS,
                access_after: ACCESS_SHADER_RESOURCE,
                war_exec: false,
                narrowed_before: false,
                narrowed_after: true,
                uav_null_elim: false,
            })
        );

        // RAW: UAV -> INDIRECT
        let raw_ind = Asked::from_scopes(&[buf(
            SYNC_COMPUTE_SHADING,
            ACCESS_UNORDERED_ACCESS,
            SYNC_EXECUTE_INDIRECT,
            ACCESS_INDIRECT_ARGUMENT,
        )]);
        assert_eq!(
            plan_barrier(raw_ind, war_narrow, &dirty),
            BarrierPlan::Global(GlobalSpec {
                sync_before: SYNC_COMPUTE_SHADING,
                sync_after: SYNC_EXECUTE_INDIRECT,
                access_before: ACCESS_UNORDERED_ACCESS,
                access_after: ACCESS_INDIRECT_ARGUMENT,
                war_exec: false,
                narrowed_before: false,
                narrowed_after: true,
                uav_null_elim: false,
            })
        );

        // Unnamed COPY -> SRV eliminates wildcard UAV(NULL)
        let copy_srv = Asked::from_scopes(&[buf(
            SYNC_COPY,
            ACCESS_COPY_DEST,
            SYNC_ALL_SHADING,
            ACCESS_SHADER_RESOURCE,
        )]);
        assert_eq!(
            plan_barrier(copy_srv, war_narrow, &dirty),
            BarrierPlan::Global(GlobalSpec {
                sync_before: SYNC_COPY,
                sync_after: SYNC_COMPUTE_SHADING | SYNC_VERTEX_SHADING | SYNC_PIXEL_SHADING,
                access_before: ACCESS_COPY_DEST,
                access_after: ACCESS_SHADER_RESOURCE,
                war_exec: false,
                narrowed_before: false,
                narrowed_after: true,
                uav_null_elim: true,
            })
        );

        // Unnamed ALL -> ALL eliminates wildcard UAV(NULL)
        let all_all = Asked::from_scopes(&[buf(
            SYNC_ALL,
            ACCESS_COMMON,
            SYNC_ALL,
            ACCESS_COMMON,
        )]);
        assert_eq!(
            plan_barrier(all_all, war_narrow, &dirty),
            BarrierPlan::Global(GlobalSpec {
                sync_before: SYNC_ALL,
                sync_after: SYNC_ALL,
                access_before: ACCESS_COMMON,
                access_after: ACCESS_COMMON,
                war_exec: false,
                narrowed_before: false,
                narrowed_after: true,
                uav_null_elim: true,
            })
        );

        // When `narrow` is OFF, unnamed barriers keep legacy UAV(NULL) fallback
        let war_only = OptFlags {
            war: true,
            narrow: false,
            dirty: false,
            join: false,
            place: false,
        };
        assert_eq!(plan_barrier(copy_srv, war_only, &dirty), BarrierPlan::LegacyUav);
    }

    #[test]
    fn dirty_tracker_conservative_init_and_midlist_narrowing() {
        let dirty = DirtyTracker::new();
        let opts = OptFlags {
            war: true,
            narrow: true,
            dirty: true,
            join: false,
            place: false,
        };

        let all_shading_uav_to_cs_srv = Asked::from_scopes(&[buf(
            SYNC_ALL_SHADING,
            ACCESS_UNORDERED_ACCESS,
            SYNC_COMPUTE_SHADING,
            ACCESS_SHADER_RESOURCE,
        )]);

        // 1. First barrier in fresh list MUST NOT narrow (cross-list safety invariant).
        match plan_barrier(all_shading_uav_to_cs_srv, opts, &dirty) {
            BarrierPlan::Global(spec) => {
                assert_eq!(
                    spec.sync_before,
                    SYNC_COMPUTE_SHADING | SYNC_VERTEX_SHADING | SYNC_PIXEL_SHADING
                );
                assert!(!spec.narrowed_before);
            }
            other => panic!("expected un-narrowed first barrier, got {other:?}"),
        }

        // 2. Identical back-to-back barrier with no work in between is elided.
        assert_eq!(
            plan_barrier(all_shading_uav_to_cs_srv, opts, &dirty),
            BarrierPlan::Skip { elided: true }
        );

        // 3. Back-to-back UAV->UAV (WAW) for COMPUTE is NOT elided after UAV->SRV (strict!).
        let all_shading_uav_to_cs_uav = Asked::from_scopes(&[buf(
            SYNC_ALL_SHADING,
            ACCESS_UNORDERED_ACCESS,
            SYNC_COMPUTE_SHADING,
            ACCESS_UNORDERED_ACCESS,
        )]);
        match plan_barrier(all_shading_uav_to_cs_uav, opts, &dirty) {
            BarrierPlan::Global(spec) => {
                assert_eq!(
                    spec.sync_before,
                    SYNC_COMPUTE_SHADING | SYNC_VERTEX_SHADING | SYNC_PIXEL_SHADING
                );
                assert_eq!(spec.access_after, ACCESS_UNORDERED_ACCESS);
            }
            other => panic!("expected WAW barrier not elided after RAW, got {other:?}"),
        }

        // 4. Mid-list compute dispatch dirties ONLY COMPUTE; ALL_SHADING narrows to COMPUTE!
        dirty.mark(DIRTY_COMPUTE, DIRTY_COMPUTE);
        match plan_barrier(all_shading_uav_to_cs_srv, opts, &dirty) {
            BarrierPlan::Global(spec) => {
                assert_eq!(spec.sync_before, SYNC_COMPUTE_SHADING);
                assert_eq!(spec.sync_after, SYNC_COMPUTE_SHADING);
                assert!(spec.narrowed_before);
            }
            other => panic!("expected narrowed COMPUTE-only barrier, got {other:?}"),
        }

        // 5. WAR after compute dispatch does NOT clear dirty writes for RAW!
        dirty.mark(DIRTY_COMPUTE, DIRTY_COMPUTE);
        let war_all_to_cs = Asked::from_scopes(&[buf(
            SYNC_ALL_SHADING,
            ACCESS_SHADER_RESOURCE,
            SYNC_COMPUTE_SHADING,
            ACCESS_UNORDERED_ACCESS,
        )]);
        match plan_barrier(war_all_to_cs, opts, &dirty) {
            BarrierPlan::Global(spec) => {
                assert!(spec.war_exec);
                assert_eq!(spec.sync_before, SYNC_COMPUTE_SHADING);
                assert_eq!(spec.access_before, ACCESS_NO_ACCESS);
                assert_eq!(spec.access_after, ACCESS_NO_ACCESS);
            }
            other => panic!("expected narrowed WAR, got {other:?}"),
        }
        // Subsequent RAW still sees DIRTY_COMPUTE!
        match plan_barrier(all_shading_uav_to_cs_srv, opts, &dirty) {
            BarrierPlan::Global(spec) => {
                assert!(!spec.war_exec);
                assert_eq!(spec.sync_before, SYNC_COMPUTE_SHADING);
            }
            other => panic!("RAW after WAR must not be elided, got {other:?}"),
        }

        // 6. Consumer isolation: COMPUTE->COMPUTE sync did NOT clear DRAWS consumer!
        let all_shading_to_draws = Asked::from_scopes(&[buf(
            SYNC_ALL_SHADING,
            ACCESS_UNORDERED_ACCESS,
            SYNC_PIXEL_SHADING,
            ACCESS_SHADER_RESOURCE,
        )]);
        match plan_barrier(all_shading_to_draws, opts, &dirty) {
            BarrierPlan::Global(spec) => {
                assert_eq!(
                    spec.sync_before,
                    SYNC_COMPUTE_SHADING | SYNC_VERTEX_SHADING | SYNC_PIXEL_SHADING
                );
                assert_eq!(spec.sync_after, SYNC_PIXEL_SHADING);
            }
            other => panic!("DRAWS consumer must still see dirty writers, got {other:?}"),
        }

        // 7. Reset restores conservative INIT (cross-list safety invariant after reset).
        dirty.reset();
        assert_eq!(dirty.raw(), DirtyTracker::INIT);
        match plan_barrier(all_shading_uav_to_cs_srv, opts, &dirty) {
            BarrierPlan::Global(spec) => {
                assert_eq!(
                    spec.sync_before,
                    SYNC_COMPUTE_SHADING | SYNC_VERTEX_SHADING | SYNC_PIXEL_SHADING
                );
                assert!(!spec.narrowed_before);
            }
            other => panic!("expected un-narrowed barrier after reset, got {other:?}"),
        }
    }

    #[test]
    fn dirty_tracker_covers_all_command_types() {
        let dirty = DirtyTracker::new();
        let opts = OptFlags::ALL;

        // Drain initial ALL state with an ALL -> ALL barrier.
        let all_all = Asked::from_scopes(&[buf(
            SYNC_ALL,
            ACCESS_COMMON,
            SYNC_ALL,
            ACCESS_COMMON,
        )]);
        assert!(matches!(plan_barrier(all_all, opts, &dirty), BarrierPlan::Global(_)));

        // After draining everything, an ALL_SHADING barrier is elided.
        let all_uav_srv = Asked::from_scopes(&[buf(
            SYNC_ALL_SHADING,
            ACCESS_UNORDERED_ACCESS,
            SYNC_ALL_SHADING,
            ACCESS_SHADER_RESOURCE,
        )]);
        assert_eq!(
            plan_barrier(all_uav_srv, opts, &dirty),
            BarrierPlan::Skip { elided: true }
        );

        // Draw / ClearRTV / ClearDSV dirties DRAWS only -> ALL_SHADING narrows to VERTEX|PIXEL!
        dirty.mark(DIRTY_DRAWS, 0);
        match plan_barrier(all_uav_srv, opts, &dirty) {
            BarrierPlan::Global(spec) => {
                assert_eq!(spec.sync_before, SYNC_VERTEX_SHADING | SYNC_PIXEL_SHADING);
                assert!(spec.narrowed_before);
            }
            other => panic!("expected DRAWS-only narrowed barrier, got {other:?}"),
        }

        // ExecuteIndirect dirties INDIRECT read -> INDIRECT>UAV WAR is NOT elided!
        dirty.mark(DIRTY_DRAWS, DIRTY_DRAWS | DIRTY_INDIRECT);
        let ind_war = Asked::from_scopes(&[buf(
            SYNC_EXECUTE_INDIRECT,
            ACCESS_INDIRECT_ARGUMENT,
            SYNC_COMPUTE_SHADING,
            ACCESS_UNORDERED_ACCESS,
        )]);
        match plan_barrier(ind_war, opts, &dirty) {
            BarrierPlan::Global(spec) => {
                assert!(spec.war_exec);
                assert_eq!(spec.sync_before, SYNC_EXECUTE_INDIRECT);
                assert_eq!(spec.sync_after, SYNC_COMPUTE_SHADING);
                assert_eq!(spec.access_before, ACCESS_NO_ACCESS);
                assert_eq!(spec.access_after, ACCESS_NO_ACCESS);
            }
            other => panic!("expected INDIRECT WAR barrier, got {other:?}"),
        }
        // Back-to-back INDIRECT>UAV WAR with no ExecuteIndirect in between IS elided!
        assert_eq!(
            plan_barrier(ind_war, opts, &dirty),
            BarrierPlan::Skip { elided: true }
        );

        // CopyResource / CopyTextureRegion / Resolve dirties COPY -> COPY>SRV is NOT elided!
        let copy_raw = Asked::from_scopes(&[buf(
            SYNC_COPY,
            ACCESS_COPY_DEST,
            SYNC_COMPUTE_SHADING,
            ACCESS_SHADER_RESOURCE,
        )]);
        assert_eq!(
            plan_barrier(copy_raw, opts, &dirty),
            BarrierPlan::Skip { elided: true }
        );
        dirty.mark(DIRTY_COPY, DIRTY_COPY);
        match plan_barrier(copy_raw, opts, &dirty) {
            BarrierPlan::Global(spec) => {
                assert_eq!(spec.sync_before, SYNC_COPY);
                assert_eq!(spec.sync_after, SYNC_COMPUTE_SHADING);
                assert_eq!(spec.access_before, ACCESS_COPY_DEST);
                assert_eq!(spec.access_after, ACCESS_SHADER_RESOURCE);
            }
            other => panic!("expected COPY->COMPUTE barrier after copy, got {other:?}"),
        }
    }

    #[cfg(windows)]
    #[test]
    fn place_pre_copy_fresh_list_narrows_after_and_keeps_other_consumers_dirty() {
        let dirty = DirtyTracker::new();
        let opts = OptFlags::ALL;
        let b = plan_place_pre_copy(&dirty, true, opts)
            .expect("a fresh list must emit a pre-copy barrier");
        assert_eq!(b.SyncAfter, D3D12_BARRIER_SYNC_COPY);
        assert_eq!(
            b.AccessAfter,
            D3D12_BARRIER_ACCESS_COPY_SOURCE | D3D12_BARRIER_ACCESS_COPY_DEST
        );
        // The COPY pre-barrier must NOT have cleared the COMPUTE->PIXEL RAW dependency.
        let compute_to_pixel = Asked::from_scopes(&[buf(
            SYNC_COMPUTE_SHADING,
            ACCESS_UNORDERED_ACCESS,
            SYNC_PIXEL_SHADING,
            ACCESS_SHADER_RESOURCE,
        )]);
        assert_ne!(
            plan_barrier(compute_to_pixel, opts, &dirty),
            BarrierPlan::Skip { elided: true }
        );
    }

    #[cfg(windows)]
    #[test]
    fn place_pre_copy_elides_when_copy_clean() {
        let dirty = DirtyTracker::new();
        let opts = OptFlags::ALL;
        assert!(plan_place_pre_copy(&dirty, true, opts).is_some());
        // No intervening mark: the COPY consumer slots are now clean.
        assert!(plan_place_pre_copy(&dirty, true, opts).is_none());
    }

    #[cfg(windows)]
    #[test]
    fn place_pre_copy_pure_war_vs_source_rar() {
        let dirty = DirtyTracker::new();
        let opts = OptFlags::ALL;
        // Clean the fresh tracker first.
        let _ = plan_place_pre_copy(&dirty, true, opts);
        assert!(plan_place_pre_copy(&dirty, true, opts).is_none());
        // Compute read only (WAR producer), no write.
        dirty.mark(0, DIRTY_COMPUTE);
        let b = plan_place_pre_copy(&dirty, true, opts).expect("WAR pre-copy barrier");
        assert_eq!(b.SyncBefore, D3D12_BARRIER_SYNC_COMPUTE_SHADING);
        assert_eq!(b.SyncAfter, D3D12_BARRIER_SYNC_COPY);
        assert_eq!(b.AccessBefore, D3D12_BARRIER_ACCESS_NO_ACCESS);
        assert_eq!(b.AccessAfter, D3D12_BARRIER_ACCESS_NO_ACCESS);
        // place_source (need_war = false): RAR is not a hazard -> elided.
        dirty.mark(0, DIRTY_COMPUTE);
        assert!(plan_place_pre_copy(&dirty, false, opts).is_none());
    }

    #[cfg(windows)]
    #[test]
    fn place_post_copy_clears_buffer_consumers_preserves_rt_ds() {
        let dirty = DirtyTracker::new();
        let opts = OptFlags::ALL;
        // Simulate an earlier CopyTextureRegion.
        dirty.mark(DIRTY_COPY, DIRTY_COPY);
        let b = plan_place_post_copy(&dirty);
        assert_eq!(b.SyncBefore, D3D12_BARRIER_SYNC_COPY);
        assert_eq!(b.AccessBefore, D3D12_BARRIER_ACCESS_COPY_DEST);
        assert_eq!(
            b.SyncAfter.0
                & (D3D12_BARRIER_SYNC_RENDER_TARGET.0 | D3D12_BARRIER_SYNC_DEPTH_STENCIL.0),
            0
        );
        assert_eq!(
            b.AccessAfter.0
                & (D3D12_BARRIER_ACCESS_RENDER_TARGET.0
                    | D3D12_BARRIER_ACCESS_DEPTH_STENCIL_READ.0
                    | D3D12_BARRIER_ACCESS_DEPTH_STENCIL_WRITE.0),
            0
        );
        // COPY -> SHADER_RESOURCE (compute) is now elided.
        let copy_srv = Asked::from_scopes(&[buf(
            SYNC_COPY,
            ACCESS_COPY_DEST,
            SYNC_COMPUTE_SHADING,
            ACCESS_SHADER_RESOURCE,
        )]);
        assert_eq!(
            plan_barrier(copy_srv, opts, &dirty),
            BarrierPlan::Skip { elided: true }
        );
        // COPY -> RENDER_TARGET is NOT elided (the draw-UAV / RT consumer slot is preserved).
        let copy_rt = Asked::from_scopes(&[buf(
            SYNC_COPY,
            ACCESS_COPY_DEST,
            SYNC_RENDER_TARGET,
            ACCESS_RENDER_TARGET,
        )]);
        assert_ne!(
            plan_barrier(copy_rt, opts, &dirty),
            BarrierPlan::Skip { elided: true }
        );
    }

    #[test]
    fn place_opt_flag_mask_parsing() {
        assert_eq!(OptFlags::parse_mask("war,narrow,dirty,join").place, false);
        assert_eq!(
            OptFlags::parse_mask("war,narrow,dirty,join,place").place,
            true
        );
        assert_eq!(OptFlags::parse_mask("place").place, true);
        assert_eq!(OptFlags::parse_mask("all").place, true);
        assert_eq!(OptFlags::ALL.place, true);
        assert_eq!(OptFlags::NONE.place, false);
    }
}

/// Fast pointer-identity hash for [`BarrierNames`] spillover sets.
#[allow(dead_code)] // #553's joining; #544's `coalesce_push` does it now
#[derive(Default)]
struct BarrierAddressHash(u64);

impl std::hash::Hasher for BarrierAddressHash {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.write_usize(usize::from(b));
        }
    }
    fn write_usize(&mut self, n: usize) {
        let h = (self.0.rotate_left(5) ^ n as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = h ^ (h >> 32);
    }
}

/// Hybrid small-inline / hash-set index of resource addresses currently held
/// by `host::rec::Rec` for barrier coalescing (`VICTORY_JOIN_BARRIERS=1`).
///
/// Up to 8 unique resources stay inline in `small` with zero heap allocation;
/// larger coalesced batches spill into `large` for O(1) conflict checks.
#[derive(Default)]
#[allow(dead_code)] // #553's joining; #544's `coalesce_push` does it now
pub(crate) struct BarrierNames {
    small: [usize; 8],
    len: usize,
    large: std::collections::HashSet<usize, std::hash::BuildHasherDefault<BarrierAddressHash>>,
}

#[allow(dead_code)] // #553's joining; #544's `coalesce_push` does it now
impl BarrierNames {
    pub(crate) fn contains(&self, key: usize) -> bool {
        if self.large.is_empty() {
            self.small[..self.len].contains(&key)
        } else {
            self.large.contains(&key)
        }
    }

    pub(crate) fn insert(&mut self, key: usize) {
        if !self.large.is_empty() {
            self.large.insert(key);
            return;
        }
        if self.small[..self.len].contains(&key) {
            return;
        }
        if self.len < self.small.len() {
            self.small[self.len] = key;
            self.len += 1;
        } else {
            self.large.reserve(16);
            for &existing in &self.small {
                self.large.insert(existing);
            }
            self.large.insert(key);
            self.len = 0;
        }
    }

    pub(crate) fn clear(&mut self) {
        self.len = 0;
        if !self.large.is_empty() {
            self.large.clear();
        }
    }
}

/// Coalesces disjoint barriers and flushes the held batch before any incoming
/// barrier that names a resource already referenced in the held batch.
#[allow(dead_code)] // #553's joining; #544's `coalesce_push` does it now
pub(crate) struct BarrierBatch<T> {
    items: Vec<T>,
    names: BarrierNames,
}

impl<T> Default for BarrierBatch<T> {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            names: BarrierNames::default(),
        }
    }
}

#[allow(dead_code)] // #553's joining; #544's `coalesce_push` does it now
impl<T> BarrierBatch<T> {
    pub(crate) fn push_or_flush(
        &mut self,
        incoming: &[T],
        keys_of: impl Fn(&T) -> [Option<usize>; 2],
        clone_item: impl Fn(&T) -> T,
        mut emit: impl FnMut(&[T]),
    ) {
        let conflicts = !self.items.is_empty()
            && incoming.iter().any(|b| {
                keys_of(b)
                    .into_iter()
                    .flatten()
                    .any(|key| self.names.contains(key))
            });
        if conflicts {
            emit(&self.items);
            self.items.clear();
            self.names.clear();
        }
        for b in incoming {
            for key in keys_of(b).into_iter().flatten() {
                self.names.insert(key);
            }
            self.items.push(clone_item(b));
        }
    }

    pub(crate) fn flush(&mut self, mut emit: impl FnMut(&[T])) {
        if self.items.is_empty() {
            return;
        }
        emit(&self.items);
        self.items.clear();
        self.names.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SYNC_COMPUTE: u32 = 0x80;
    const SYNC_PIXEL: u32 = 0x4;
    const SYNC_COPY: u32 = 0x200;
    const SYNC_ALL: u32 = 0x1;
    const SYNC_SPLIT: u32 = 0x8000_0000;
    const ACC_UNORDERED: u32 = 0x10;
    const ACC_SHADER_RESOURCE: u32 = 0x80;
    const ACC_COPY_SOURCE: u32 = 0x800;
    const ACC_NO_ACCESS: u32 = 0x8000_0000;
    const LAYOUT_COMMON: u32 = 0;
    const LAYOUT_GENERIC_READ: u32 = 1;
    const LAYOUT_RENDER_TARGET: u32 = 2;
    const LAYOUT_UNORDERED_ACCESS: u32 = 3;
    const LAYOUT_DEPTH_STENCIL_WRITE: u32 = 4;
    const LAYOUT_DEPTH_STENCIL_READ: u32 = 5;
    const LAYOUT_SHADER_RESOURCE: u32 = 6;
    const LAYOUT_COPY_SOURCE: u32 = 7;
    const LAYOUT_COPY_DEST: u32 = 8;
    const LAYOUT_UNDEFINED: u32 = u32::MAX;

    fn make_texture_raw(
        resource: u64,
        sync_before: u32,
        sync_after: u32,
        access_before: u32,
        access_after: u32,
        layout_before: u32,
        layout_after: u32,
    ) -> TextureRaw {
        TextureRaw {
            scope: Scope {
                sync_before,
                sync_after,
                access_before,
                access_after,
            },
            layout_before,
            layout_after,
            resource: resource as usize as *const core::ffi::c_void,
            subresources: [u32::MAX, 0, 0, 0, 0, 0],
            flags: 0,
            _pad: 0,
        }
    }

    #[test]
    fn plan_parses_texture_buffer_and_global_groups() {
        let tex_barriers = [
            // Non-noop UAV -> SRV texture transition: kept as TextureWait, no global barrier.
            make_texture_raw(
                0x1111_0000,
                SYNC_COMPUTE,
                SYNC_PIXEL,
                ACC_UNORDERED,
                ACC_SHADER_RESOURCE,
                LAYOUT_UNORDERED_ACCESS,
                LAYOUT_SHADER_RESOURCE,
            ),
            // No-op read -> read texture barrier: skipped completely.
            make_texture_raw(
                0x2222_0000,
                SYNC_PIXEL,
                SYNC_COMPUTE,
                ACC_SHADER_RESOURCE,
                ACC_COPY_SOURCE,
                LAYOUT_SHADER_RESOURCE,
                LAYOUT_COPY_SOURCE,
            ),
            // Null resource UAV -> UAV texture barrier: promoted to global.
            make_texture_raw(
                0,
                SYNC_COMPUTE,
                SYNC_COMPUTE,
                ACC_UNORDERED,
                ACC_UNORDERED,
                LAYOUT_UNORDERED_ACCESS,
                LAYOUT_UNORDERED_ACCESS,
            ),
        ];
        let buf_barriers = [
            BufferRaw {
                scope: Scope {
                    sync_before: SYNC_PIXEL,
                    sync_after: SYNC_COMPUTE,
                    access_before: ACC_UNORDERED,
                    access_after: ACC_SHADER_RESOURCE,
                },
                resource: 0x3333_0000usize as *const core::ffi::c_void,
                offset: 0,
                size: 4096,
            },
            // NO_ACCESS before: no-op buffer barrier.
            BufferRaw {
                scope: Scope {
                    sync_before: SYNC_COMPUTE,
                    sync_after: SYNC_PIXEL,
                    access_before: ACC_NO_ACCESS,
                    access_after: ACC_SHADER_RESOURCE,
                },
                resource: 0x4444_0000usize as *const core::ffi::c_void,
                offset: 0,
                size: 1024,
            },
        ];

        let groups_tex_only = [Group {
            kind: TEXTURE,
            count: 2,
            barriers: tex_barriers.as_ptr().cast(),
        }];
        let plan = unsafe { Plan::of(1, groups_tex_only.as_ptr().cast()) };
        assert_eq!(plan.global, Asked::NONE);
        assert!(plan.global.is_none());
        assert_eq!(plan.all_stages, COMPUTE);
        assert_eq!(plan.buffer_count, 0);
        assert_eq!(plan.textures.len(), 1);
        assert_eq!(plan.textures[0].resource, 0x1111_0000);
        assert_eq!(plan.textures[0].before_state(), Some(0x8));
        assert_eq!(plan.textures[0].after_state(), Some(0xC0));

        // Mixed group with texture + buffer + null-resource texture barrier.
        let mixed_groups = [
            Group {
                kind: TEXTURE,
                count: tex_barriers.len() as u32,
                barriers: tex_barriers.as_ptr().cast(),
            },
            Group {
                kind: BUFFER,
                count: buf_barriers.len() as u32,
                barriers: buf_barriers.as_ptr().cast(),
            },
        ];
        let mixed = unsafe { Plan::of(2, mixed_groups.as_ptr().cast()) };
        assert_eq!(mixed.textures.len(), 1);
        assert_eq!(mixed.buffer_count, 1);
        assert_eq!(mixed.global.stages(), COMPUTE | DRAWS);
        assert_eq!(mixed.all_stages, COMPUTE | DRAWS);

        // Malformed pointers/counts safely fall back to Asked::ALL.
        let null_plan = unsafe { Plan::of(1, core::ptr::null()) };
        assert_eq!(null_plan.global, Asked::ALL);
        assert!(null_plan.textures.is_empty());
        let bad_kind = [Group {
            kind: 99,
            count: 0,
            barriers: core::ptr::null(),
        }];
        let bad_plan = unsafe { Plan::of(1, bad_kind.as_ptr().cast()) };
        assert_eq!(bad_plan.global, Asked::ALL);
    }

    #[test]
    fn plan_rejects_ineligible_texture_barriers_into_global_asked() {
        let mut subresource = make_texture_raw(
            0x1111_0000,
            SYNC_COMPUTE,
            SYNC_PIXEL,
            ACC_UNORDERED,
            ACC_SHADER_RESOURCE,
            LAYOUT_UNORDERED_ACCESS,
            LAYOUT_SHADER_RESOURCE,
        );
        subresource.subresources = [0, 1, 0, 0, 0, 0];

        let mut discard = make_texture_raw(
            0x1111_0000,
            SYNC_COMPUTE,
            SYNC_PIXEL,
            ACC_UNORDERED,
            ACC_SHADER_RESOURCE,
            LAYOUT_UNORDERED_ACCESS,
            LAYOUT_SHADER_RESOURCE,
        );
        discard.flags = 1;

        let split_before = make_texture_raw(
            0x1111_0000,
            SYNC_COMPUTE | SYNC_SPLIT,
            SYNC_PIXEL,
            ACC_UNORDERED,
            ACC_SHADER_RESOURCE,
            LAYOUT_UNORDERED_ACCESS,
            LAYOUT_SHADER_RESOURCE,
        );
        let split_after_none = make_texture_raw(
            0x1111_0000,
            SYNC_COMPUTE,
            0,
            ACC_UNORDERED,
            ACC_SHADER_RESOURCE,
            LAYOUT_UNORDERED_ACCESS,
            LAYOUT_SHADER_RESOURCE,
        );
        let unsupported_after_sync = make_texture_raw(
            0x1111_0000,
            SYNC_COMPUTE,
            SYNC_COPY,
            ACC_UNORDERED,
            ACC_SHADER_RESOURCE,
            LAYOUT_UNORDERED_ACCESS,
            LAYOUT_SHADER_RESOURCE,
        );
        let unnamed_before = make_texture_raw(
            0x1111_0000,
            SYNC_ALL,
            SYNC_PIXEL,
            ACC_UNORDERED,
            ACC_SHADER_RESOURCE,
            LAYOUT_UNORDERED_ACCESS,
            LAYOUT_SHADER_RESOURCE,
        );
        let ambiguous_access = make_texture_raw(
            0x1111_0000,
            SYNC_COMPUTE,
            SYNC_PIXEL,
            ACC_UNORDERED | ACC_SHADER_RESOURCE,
            ACC_SHADER_RESOURCE,
            LAYOUT_UNORDERED_ACCESS,
            LAYOUT_SHADER_RESOURCE,
        );
        let undefined_layout = make_texture_raw(
            0x1111_0000,
            SYNC_COMPUTE,
            SYNC_PIXEL,
            ACC_UNORDERED,
            ACC_SHADER_RESOURCE,
            LAYOUT_UNDEFINED,
            LAYOUT_SHADER_RESOURCE,
        );
        let unsupported_layout = make_texture_raw(
            0x1111_0000,
            SYNC_COMPUTE,
            SYNC_PIXEL,
            ACC_UNORDERED,
            ACC_SHADER_RESOURCE,
            LAYOUT_COMMON,
            LAYOUT_GENERIC_READ,
        );

        let rejected = [
            subresource,
            discard,
            split_before,
            split_after_none,
            unsupported_after_sync,
            unnamed_before,
            ambiguous_access,
            undefined_layout,
            unsupported_layout,
        ];
        for (i, raw) in rejected.iter().enumerate() {
            let expected_asked = unsafe {
                let g = [Group {
                    kind: TEXTURE,
                    count: 1,
                    barriers: (raw as *const TextureRaw).cast(),
                }];
                Asked::of(1, g.as_ptr().cast())
            };
            let g = [Group {
                kind: TEXTURE,
                count: 1,
                barriers: (raw as *const TextureRaw).cast(),
            }];
            let plan = unsafe { Plan::of(1, g.as_ptr().cast()) };
            assert!(plan.textures.is_empty(), "case {i} must be rejected");
            assert_eq!(
                plan.global, expected_asked,
                "case {i} must merge into Asked"
            );
        }
    }

    #[test]
    fn barrier_state_whitelist_requires_matching_supported_pairs() {
        assert_eq!(
            barrier_state(LAYOUT_UNORDERED_ACCESS, ACC_UNORDERED),
            Some(0x8)
        );
        assert_eq!(barrier_state(20, ACC_UNORDERED), Some(0x8));
        assert_eq!(barrier_state(26, ACC_UNORDERED), Some(0x8));
        assert_eq!(
            barrier_state(LAYOUT_SHADER_RESOURCE, ACC_SHADER_RESOURCE),
            Some(0xC0)
        );
        assert_eq!(barrier_state(21, ACC_SHADER_RESOURCE), Some(0xC0));
        assert_eq!(barrier_state(27, ACC_SHADER_RESOURCE), Some(0xC0));

        // Unsupported layouts, mismatched pairs, and ambiguous/no-access masks return None.
        assert_eq!(barrier_state(LAYOUT_RENDER_TARGET, ACC_NO_ACCESS), None);
        assert_eq!(
            barrier_state(LAYOUT_DEPTH_STENCIL_WRITE, ACC_NO_ACCESS),
            None
        );
        assert_eq!(
            barrier_state(LAYOUT_DEPTH_STENCIL_READ, ACC_NO_ACCESS),
            None
        );
        assert_eq!(barrier_state(LAYOUT_COPY_SOURCE, ACC_COPY_SOURCE), None);
        assert_eq!(barrier_state(LAYOUT_COPY_DEST, ACC_NO_ACCESS), None);
        assert_eq!(
            barrier_state(LAYOUT_GENERIC_READ, ACC_SHADER_RESOURCE),
            None
        );
        assert_eq!(barrier_state(LAYOUT_COMMON, ACC_UNORDERED), None);
        assert_eq!(barrier_state(LAYOUT_UNDEFINED, ACC_SHADER_RESOURCE), None);
        assert_eq!(barrier_state(LAYOUT_UNDEFINED, ACC_NO_ACCESS), None);
        assert_eq!(barrier_state(LAYOUT_COMMON, 0), None);
        assert_eq!(
            barrier_state(LAYOUT_UNORDERED_ACCESS, ACC_SHADER_RESOURCE),
            None
        );
        assert_eq!(barrier_state(LAYOUT_SHADER_RESOURCE, ACC_UNORDERED), None);
        assert_eq!(
            barrier_state(LAYOUT_UNORDERED_ACCESS, ACC_UNORDERED | ACC_SHADER_RESOURCE),
            None
        );
        assert_eq!(barrier_state(999, ACC_UNORDERED), None);
    }

    #[test]
    fn classify_normal_texture_handles_transitions_uavs_and_non_uav_fallback() {
        const ALLOW_UAV: u32 = 0x4;
        const DEPTH_ONLY: u32 = 0x2;
        assert_eq!(
            classify_normal_texture(ALLOW_UAV, 0x8, 0xC0),
            TextureAction::Transition(0x8, 0xC0)
        );
        assert_eq!(
            classify_normal_texture(ALLOW_UAV, 0x8, 0x8),
            TextureAction::Uav
        );
        // Non-UAV texture with before == after must not emit an illegal UAV barrier.
        assert_eq!(
            classify_normal_texture(DEPTH_ONLY, 0x8, 0x8),
            TextureAction::FallbackGlobal
        );
        // Non-whitelisted pairs fall back.
        assert_eq!(
            classify_normal_texture(ALLOW_UAV, 0xC0, 0x8),
            TextureAction::FallbackGlobal
        );
        assert_eq!(
            classify_normal_texture(ALLOW_UAV, 0x4, 0x4),
            TextureAction::FallbackGlobal
        );
        assert_eq!(
            classify_normal_texture(ALLOW_UAV, 0, 0),
            TextureAction::FallbackGlobal
        );
    }

    #[test]
    fn texture_wait_asked_and_merge_preserve_stage_and_unnamed_bits() {
        let tw = TextureWait {
            resource: 0x5555_0000,
            sync_before: SYNC_COMPUTE,
            sync_after: SYNC_PIXEL,
            access_before: ACC_UNORDERED,
            access_after: ACC_SHADER_RESOURCE,
            layout_before: LAYOUT_UNORDERED_ACCESS,
            layout_after: LAYOUT_SHADER_RESOURCE,
        };
        assert_eq!(tw.asked().stages(), COMPUTE);
        assert!(tw.asked().named());
        let merged = Asked::NONE.merge(tw.asked());
        assert_eq!(merged.stages(), COMPUTE);
        assert!(Asked::from_word(merged.word()).named());
        // Unknown sync_before bit promotes to UNNAMED (all shaders).
        let broad = TextureWait {
            sync_before: 1 << 30,
            ..tw
        };
        assert!(!broad.asked().named());
        assert_eq!(broad.asked(), Asked::ALL);
    }

    #[test]
    #[ignore = "microbenchmark: rustc --edition 2024 --test -O waits.rs && /tmp/waits_rel --ignored --nocapture"]
    fn bench_plan_parse_1000_groups() {
        let mut raws = Vec::with_capacity(1000);
        for i in 0..1000u64 {
            raws.push(make_texture_raw(
                0x1000_0000 + i * 64,
                SYNC_COMPUTE,
                SYNC_PIXEL,
                ACC_UNORDERED,
                if i.is_multiple_of(2) {
                    ACC_SHADER_RESOURCE
                } else {
                    ACC_UNORDERED
                },
                LAYOUT_UNORDERED_ACCESS,
                if i.is_multiple_of(2) {
                    LAYOUT_SHADER_RESOURCE
                } else {
                    LAYOUT_UNORDERED_ACCESS
                },
            ));
        }
        let groups: Vec<Group> = raws
            .chunks(1)
            .map(|c| Group {
                kind: TEXTURE,
                count: 1,
                barriers: c.as_ptr().cast(),
            })
            .collect();
        let start = std::time::Instant::now();
        let mut total = 0usize;
        for _ in 0..1000 {
            let plan = unsafe { Plan::of(groups.len() as u32, groups.as_ptr().cast()) };
            total += plan.textures.len();
            std::hint::black_box(plan);
        }
        let elapsed = start.elapsed() / 1000;
        println!("Plan::of(1000 texture groups): {elapsed:?}, total={total}");
    }

    #[test]
    fn barrier_batch_coalesces_inline_spillover_and_flushes_on_conflict() {
        fn push(
            batch: &mut BarrierBatch<([Option<usize>; 2], u32)>,
            flushes: &mut Vec<Vec<u32>>,
            items: &[([Option<usize>; 2], u32)],
        ) {
            batch.push_or_flush(
                items,
                |(keys, _)| *keys,
                |x| *x,
                |pending| flushes.push(pending.iter().map(|(_, id)| *id).collect()),
            );
        }

        let mut batch: BarrierBatch<([Option<usize>; 2], u32)> = BarrierBatch::default();
        let mut flushes: Vec<Vec<u32>> = Vec::new();

        // 1. 10 distinct resources spill cleanly from inline[8] into the
        //    spillover HashSet without triggering a premature flush.
        for i in 1usize..=10 {
            push(&mut batch, &mut flushes, &[([Some(i * 0x100), None], i as u32)]);
        }
        // Unnamed global UAV barrier ([None, None]) coalesces into the batch.
        push(&mut batch, &mut flushes, &[([None, None], 11)]);
        assert!(flushes.is_empty());

        // 2. Aliasing barrier naming a held resource solely in `pResourceBefore`
        //    (slot 0) flushes the held batch first to preserve ordering.
        push(&mut batch, &mut flushes, &[([Some(0x500), Some(0xB00)], 12)]);
        assert_eq!(flushes, vec![vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]]);

        // 3. Subsequent distinct resource stays coalesced; then an aliasing
        //    barrier naming `0xB00` in `pResourceAfter` (slot 1) flushes first.
        push(&mut batch, &mut flushes, &[([Some(0xC00), None], 13)]);
        assert_eq!(flushes.len(), 1);
        push(&mut batch, &mut flushes, &[([Some(0xD00), Some(0xB00)], 14)]);
        assert_eq!(flushes.len(), 2);
        assert_eq!(flushes[1], vec![12, 13]);

        // 4. Explicit flush drains remaining items cleanly.
        batch.flush(|pending| flushes.push(pending.iter().map(|(_, id)| *id).collect()));
        assert_eq!(flushes.len(), 3);
        assert_eq!(flushes[2], vec![14]);
        batch.flush(|pending| flushes.push(pending.iter().map(|(_, id)| *id).collect()));
        assert_eq!(flushes.len(), 3);
    }
}
