//! Mesh dispatches on a host without mesh shaders (D3D12 mesh shader tier 0: AMD RDNA 1, such as
//! the RX 5700 XT, and NVIDIA before Turing). The title's mesh program runs as a compute program
//! whose groups each write a record of what they output (`larp_shader::emit::mesh_records`) into
//! one buffer of ours, then a draw of ours reads the records back: one instance a group, three
//! vertices a primitive (`crate::pipeline::host::MeshRecords`, `crate::draw`). The buffer stays
//! an unordered access view for both: a UAV barrier orders the compute pass before the draw.
//! Each part of a dispatch writes at a place of its own in the buffer, taken in turn as a ring
//! through a host list ([`ring_on`], `crate::draw::State::records_place`): the next part's
//! compute pass needs no barrier behind the draw before it, only at the list's first part and
//! when the ring goes round. Before, every part wrote at the start, and a barrier before each
//! compute pass made the card finish the draw before (two drains a mesh dispatch, which were
//! most of the card's time on an RX 5700 XT). A dispatch whose records do not fit runs in parts.

use std::sync::OnceLock;

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_SAMPLE_DESC;

/// The records' buffer.
pub(crate) struct Records {
    pub(crate) buffer: ID3D12Resource,
    pub(crate) gpu: u64,
    pub(crate) bytes: u64,
}

// SAFETY: D3D12 resources are free-threaded.
unsafe impl Send for Records {}
// SAFETY: as above; nothing here changes after it is made.
unsafe impl Sync for Records {}

/// Bytes of the buffer: `LARP_MESH_RECORDS_MB` (16 to 1024), else 128 MiB (64 before: in play31
/// on an RX 5700 XT a quarter of the street's parts were records' extra parts, run whether their
/// groups were there or not, which 128 MiB left out, play32: its compute passes 11.5 to 5.2 ms a
/// frame, the whole card's 70 to 59). A part of a dispatch
/// takes as many groups as fit. With batches overlapped ([`batch_overlap`]) 192 MiB: each batch
/// has half, and with 64 MiB a half some 48 records a second ran empty in the street (play
/// 20261214-215256).
fn bytes() -> u64 {
    let mb = std::env::var("LARP_MESH_RECORDS_MB")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .map_or(if overlap_wanted() { 192 } else { 128 }, |mb| mb.clamp(16, 1024));
    mb << 20
}

/// The records' buffer, made on first use; none if the host gives no memory for it (said once).
pub(crate) fn records() -> Option<&'static Records> {
    static MADE: OnceLock<Option<Records>> = OnceLock::new();
    MADE.get_or_init(|| {
        let host = crate::host::host()?;
        let size = bytes();
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: size,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let mut made: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a buffer (buffers start common: each list promotes it to
        // unordered access at its first use).
        let r = unsafe {
            host.device.CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                &desc,
                D3D12_RESOURCE_STATE_COMMON,
                None,
                &mut made,
            )
        };
        let buffer = match (r, made) {
            (Ok(()), Some(b)) => b,
            (r, _) => {
                tracing::warn!(error = ?r.err(), size, "mesh records: no buffer, mesh dispatches are dropped");
                return None;
            }
        };
        crate::hostmem::committed(crate::hostmem::Pool::Bind, &heap, &buffer);
        crate::host::note_buffer("mesh records", &buffer, size);
        crate::host::name(&buffer, || "mesh records".to_owned());
        // SAFETY: a plain query of a live buffer.
        let gpu = unsafe { buffer.GetGPUVirtualAddress() };
        tracing::info!(mib = size >> 20, "mesh records: buffer made");
        Some(Records { buffer, gpu, bytes: size })
    })
    .as_ref()
}

/// Whether parts of mesh dispatches take places of their own in the records' buffer
/// (`LARP_MESH_RECORDS_RING`, on unless `0` or `off`), so that the draw before a part's compute
/// pass is not waited for. Off: every part at the start, with a barrier before it.
pub(crate) fn ring_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_MESH_RECORDS_RING")
            .map(|v| {
                let v = v.trim();
                v != "0" && !v.eq_ignore_ascii_case("off")
            })
            .unwrap_or(true);
        tracing::info!(on, "mesh records: each part at a place of its own in the buffer, no wait for the draw before (LARP_MESH_RECORDS_RING)");
        on
    })
}

/// Parts placed in the ring and those of them that waited (a list's first, or the ring going
/// round), for the line every few thousand parts.
static PLACED: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

/// A part took its place in the ring ([`ring_on`]); `waited`: with a barrier before it.
pub(crate) fn placed(waited: bool) {
    use std::sync::atomic::Ordering::Relaxed;
    let n = PLACED[0].fetch_add(1, Relaxed) + 1;
    let w = PLACED[1].fetch_add(u64::from(waited), Relaxed) + u64::from(waited);
    if n == 1_000 || n % 200_000 == 0 {
        tracing::info!(parts = n, waited = w, "mesh records: parts placed in the ring, those after a barrier");
    }
}

/// Whether a mesh pipeline whose compute pass writes an index list draws its records indexed
/// (`LARP_MESH_RECORDS_INDEXED=1`; off by default: play29 on an RX 5700 XT drew the street's
/// records slower so, 27 ms a frame against 22, the transitions of the list a part adding to
/// what costs there, some 3,750 parts a frame of 12 us each whatever they draw): the card
/// shades each vertex of a
/// group once and reuses it for every primitive that names it
/// (`larp_shader::emit::mesh_records_vs_indexed`), where the plain draw shades three corners of
/// every primitive the program may declare (on an RX 5700 XT the records' draws were the
/// largest part of the card's time, and fewer pixels left them as they were). Off: the plain
/// draw (the compute pass still writes the list).
pub(crate) fn indexed_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_MESH_RECORDS_INDEXED").is_ok_and(|v| {
            let v = v.trim();
            v == "1" || v.eq_ignore_ascii_case("on")
        });
        tracing::info!(on, "mesh records: drawn indexed, each vertex shaded once (LARP_MESH_RECORDS_INDEXED)");
        on
    })
}

/// Bytes of the index list's buffer: `LARP_MESH_INDICES_MB` (4 to 256), else 16 MiB. A part of
/// a dispatch takes as many groups as both buffers hold.
fn index_bytes() -> u64 {
    let mb = std::env::var("LARP_MESH_INDICES_MB")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .map_or(16, |mb| mb.clamp(4, 256));
    mb << 20
}

/// The index list's buffer ([`indexed_on`]), made on first use; none if the host gives no
/// memory for it (said once). Between mesh dispatches it is in the common state: a part's
/// compute pass writes it as an unordered access view, its draw reads it as the index buffer,
/// and the dispatch leaves it common again ([`transition`]).
pub(crate) fn indices() -> Option<&'static Records> {
    static MADE: OnceLock<Option<Records>> = OnceLock::new();
    MADE.get_or_init(|| {
        let host = crate::host::host()?;
        let size = index_bytes();
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let desc = D3D12_RESOURCE_DESC {
            Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
            Width: size,
            Height: 1,
            DepthOrArraySize: 1,
            MipLevels: 1,
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
            Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
            ..Default::default()
        };
        let mut made: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a buffer, in the common state.
        let r = unsafe {
            host.device.CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                &desc,
                D3D12_RESOURCE_STATE_COMMON,
                None,
                &mut made,
            )
        };
        let buffer = match (r, made) {
            (Ok(()), Some(b)) => b,
            (r, _) => {
                tracing::warn!(error = ?r.err(), size, "mesh records: no index list buffer, mesh dispatches that write one are dropped");
                return None;
            }
        };
        crate::hostmem::committed(crate::hostmem::Pool::Bind, &heap, &buffer);
        crate::host::note_buffer("mesh record indices", &buffer, size);
        crate::host::name(&buffer, || "mesh record indices".to_owned());
        // SAFETY: a plain query of a live buffer.
        let gpu = unsafe { buffer.GetGPUVirtualAddress() };
        tracing::info!(mib = size >> 20, "mesh records: index list buffer made");
        Some(Records { buffer, gpu, bytes: size })
    })
    .as_ref()
}

/// A transition of `r`'s buffer, whole, from `before` to `after` (`None` if they are the same).
pub(crate) fn transition(
    r: &Records,
    before: D3D12_RESOURCE_STATES,
    after: D3D12_RESOURCE_STATES,
) -> Option<D3D12_RESOURCE_BARRIER> {
    (before != after).then(|| D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                // SAFETY: a borrowed pointer the barrier never releases.
                pResource: unsafe { std::mem::transmute_copy(&r.buffer) },
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: before,
                StateAfter: after,
            }),
        },
    })
}

/// A UAV barrier on `r`'s buffer.
pub(crate) fn uav(r: &Records) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            UAV: std::mem::ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER {
                // SAFETY: a borrowed pointer the barrier never releases.
                pResource: unsafe { std::mem::transmute_copy(&r.buffer) },
            }),
        },
    }
}

/// The barriers in `barriers` that are there, in one call.
pub(crate) fn barriers(list: &ID3D12GraphicsCommandList, barriers: &[Option<D3D12_RESOURCE_BARRIER>]) {
    let some: Vec<D3D12_RESOURCE_BARRIER> = barriers.iter().flatten().cloned().collect();
    if !some.is_empty() {
        // SAFETY: an open list; the buffers live as long as the process.
        unsafe { crate::drawcalls::timed(crate::drawcalls::Call::Barrier, || list.ResourceBarrier(&some)) };
    }
}

/// Parts of mesh dispatches run as records: of direct dispatches, of indirect executions (every
/// part of every record up to the execution's most, run whether its groups are there or not),
/// indirect executions, and the largest most of one.
static PARTS: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// A part of a mesh dispatch run as records was recorded (`indirect`: of an indirect execution).
pub(crate) fn part(indirect: bool) {
    use std::sync::atomic::Ordering::Relaxed;
    let n = PARTS[usize::from(indirect)].fetch_add(1, Relaxed) + 1;
    let all = n + PARTS[usize::from(!indirect)].load(Relaxed);
    if all % 250_000 == 0 {
        tracing::info!(
            direct = PARTS[0].load(Relaxed),
            indirect = PARTS[1].load(Relaxed),
            indirect_executions = PARTS[2].load(Relaxed),
            largest_most = PARTS[3].load(Relaxed),
            "mesh records: parts so far, of direct dispatches and of indirect executions (each record's parts up to their most)"
        );
    }
}

/// An indirect execution of mesh dispatches run as records, of at most `most` records.
pub(crate) fn indirect_execution(most: u32) {
    use std::sync::atomic::Ordering::Relaxed;
    PARTS[2].fetch_add(1, Relaxed);
    PARTS[3].fetch_max(u64::from(most), Relaxed);
}

/// Whether the records' barriers name the stages they order (`LARP_MESH_RECORDS_SYNC`, `precise`
/// unless `legacy`): an enhanced buffer barrier from the part's compute pass to its draw's vertex
/// shading, and before a compute pass that writes a place used before, from the vertex shading
/// and compute of earlier parts to it. The legacy UAV barrier says no stage, and the driver waits
/// for all the work before it, the draws of earlier parts too; a frame of the street on an RX
/// 5700 XT runs some 3,500 parts (play30), each about 12 us whatever it draws.
pub(crate) fn precise_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = !std::env::var("LARP_MESH_RECORDS_SYNC").is_ok_and(|v| v.trim().eq_ignore_ascii_case("legacy"));
        tracing::info!(on, "mesh records: barriers that name the stages they order (LARP_MESH_RECORDS_SYNC)");
        on
    })
}

/// An enhanced barrier on `r`'s whole buffer, unordered access to unordered access, from the
/// stages `before` to the stages `after`.
fn buffer_barrier(list: &crate::host::HostList, r: &Records, before: D3D12_BARRIER_SYNC, after: D3D12_BARRIER_SYNC) {
    let b = D3D12_BUFFER_BARRIER {
        SyncBefore: before,
        SyncAfter: after,
        AccessBefore: D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
        AccessAfter: D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
        // SAFETY: a borrowed pointer the barrier never releases.
        pResource: unsafe { std::mem::transmute_copy(&r.buffer) },
        Offset: 0,
        Size: u64::MAX,
    };
    let group = D3D12_BARRIER_GROUP {
        Type: D3D12_BARRIER_TYPE_BUFFER,
        NumBarriers: 1,
        Anonymous: D3D12_BARRIER_GROUP_0 { pBufferBarriers: &b },
    };
    // SAFETY: an open list; the buffer lives as long as the process.
    unsafe { list.list7.Barrier(&[group]) };
}

/// Before a part's compute pass: with `wait` (the list's first part, or the ring went round) the
/// earlier parts' uses of the records' buffer `r` are finished, and `other` (a transition of
/// the index list) is recorded.
pub(crate) fn before_compute(list: &crate::host::HostList, r: &Records, wait: bool, other: Option<D3D12_RESOURCE_BARRIER>) {
    if precise_on() {
        if wait {
            buffer_barrier(list, r, D3D12_BARRIER_SYNC_VERTEX_SHADING | D3D12_BARRIER_SYNC_COMPUTE_SHADING, D3D12_BARRIER_SYNC_COMPUTE_SHADING);
        }
        barriers(&list.list, &[other]);
    } else {
        barriers(&list.list, &[wait.then(|| uav(r)), other]);
    }
}

/// After a part's compute pass: its records written before its draw reads them, and `other` (a
/// transition of the index list) is recorded.
pub(crate) fn after_compute(list: &crate::host::HostList, r: &Records, other: Option<D3D12_RESOURCE_BARRIER>) {
    if precise_on() {
        buffer_barrier(list, r, D3D12_BARRIER_SYNC_COMPUTE_SHADING, D3D12_BARRIER_SYNC_VERTEX_SHADING);
        barriers(&list.list, &[other]);
    } else {
        barriers(&list.list, &[Some(uav(r)), other]);
    }
}

/// The most indirect mesh executions run as records gathered into one batch
/// (`LARP_MESH_RECORDS_BATCH`, 0 to 1024, else 32; 0: none, each runs at
/// once): their clamps, then their compute passes, then their draws, with
/// four barriers a batch instead of two or three an execution
/// (`crate::draw::State::flush_mesh`). Each record's groups take a place in
/// the records' buffer the clamp gives (`crate::indirect`
/// `mesh_records_batch_args`); a record the buffer has no room left for in
/// its batch runs empty, which the frame report says.
///
/// `LARP_MESH_RECORDS_BATCH_ALT=<n>` with `LARP_MESH_BATCH_STATE_ALTERNATE`: the "new" windows
/// gather at most `n` instead, for measuring a size against the other in one run (the size
/// only decides when a batch is full, so it may change at any moment).
pub(crate) fn batch_size() -> usize {
    static ALT: OnceLock<Option<usize>> = OnceLock::new();
    let alt = *ALT.get_or_init(|| {
        let n = std::env::var("LARP_MESH_RECORDS_BATCH_ALT").ok().and_then(|v| v.trim().parse::<usize>().ok()).map(|n| n.clamp(1, 1024));
        if let Some(n) = n {
            tracing::info!(n, "mesh records: batches of at most this many in the alternate's new windows (LARP_MESH_RECORDS_BATCH_ALT)");
        }
        n
    });
    if let Some(n) = alt
        && !BATCH_STATE_OFF.load(std::sync::atomic::Ordering::Relaxed)
        && alternate_only() == Some("size")
    {
        return n;
    }
    static SIZE: OnceLock<usize> = OnceLock::new();
    *SIZE.get_or_init(|| {
        let n = std::env::var("LARP_MESH_RECORDS_BATCH")
            .ok()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .map_or(32, |n| n.min(1024));
        tracing::info!(n, "mesh records: indirect executions gathered into batches of at most this many (LARP_MESH_RECORDS_BATCH)");
        n
    })
}

/// Whether a mesh pipeline drawn indexed ([`indexed_on`]) joins the list's batches
/// (`LARP_MESH_BATCH_INDEXED`, on unless `0` / `off`): its compute pass writes its index list
/// at a place of the index list's ring the clamp takes (`crate::indirect`
/// `mesh_records_batch_args`), and its draw is an indexed one of that place, so the card shades
/// each vertex of a group once where the plain draw shades three corners of each of its
/// primitives, those the program culled too. Drawn indexed one by one, play29 lost to the plain
/// draw (some 3,750 parts a frame of 12 us each with their index list's transitions); in a
/// batch the transitions are three a batch.
pub(crate) fn batch_indexed() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    crate::perf_flags::env_bool(&ON, "LARP_MESH_BATCH_INDEXED", "mesh records: pipelines drawn indexed join the batches")
}

/// The command signature of a batched record drawn indexed ([`batch_indexed`]): its compute
/// pass (`draw` false: the records' address into root parameter `param`, the index list's into
/// `ix`, then a dispatch) or its draw (the records' address into `param`, the index buffer
/// view, then an indexed draw), under `root`, made once.
pub(crate) fn batch_signature_ix(root: &ID3D12RootSignature, param: u32, ix: u32, draw: bool) -> Option<ID3D12CommandSignature> {
    type Made = Vec<(usize, u32, u32, bool, ID3D12RootSignature, ID3D12CommandSignature)>;
    static MADE: std::sync::Mutex<Made> = std::sync::Mutex::new(Vec::new());
    let key = windows::core::Interface::as_raw(root) as usize;
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((.., s)) = made.iter().find(|(k, p, i, d, ..)| (*k, *p, *i, *d) == (key, param, ix, draw)) {
        return Some(s.clone());
    }
    let uav = |p: u32| D3D12_INDIRECT_ARGUMENT_DESC {
        Type: D3D12_INDIRECT_ARGUMENT_TYPE_UNORDERED_ACCESS_VIEW,
        Anonymous: D3D12_INDIRECT_ARGUMENT_DESC_0 { UnorderedAccessView: D3D12_INDIRECT_ARGUMENT_DESC_0_4 { RootParameterIndex: p } },
    };
    let plain = |t| D3D12_INDIRECT_ARGUMENT_DESC { Type: t, ..Default::default() };
    let arguments: Vec<D3D12_INDIRECT_ARGUMENT_DESC> = if draw {
        vec![uav(param), plain(D3D12_INDIRECT_ARGUMENT_TYPE_INDEX_BUFFER_VIEW), plain(D3D12_INDIRECT_ARGUMENT_TYPE_DRAW_INDEXED)]
    } else {
        vec![uav(param), uav(ix), plain(D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH)]
    };
    let desc = D3D12_COMMAND_SIGNATURE_DESC {
        ByteStride: crate::indirect::BATCH_IX_RECORD_BYTES as u32,
        NumArgumentDescs: arguments.len() as u32,
        pArgumentDescs: arguments.as_ptr(),
        NodeMask: 0,
    };
    let mut signature: Option<ID3D12CommandSignature> = None;
    // SAFETY: a description of three arguments under `root`, which has the parameters.
    let r = unsafe { crate::host::host()?.device.CreateCommandSignature(&desc, root, &mut signature) };
    match (r, signature) {
        (Ok(()), Some(s)) => {
            made.push((key, param, ix, draw, root.clone(), s.clone()));
            Some(s)
        }
        (r, _) => {
            tracing::warn!(error = ?r.err(), param, ix, draw, "mesh records: no command signature for a batched indexed record, its draws are dropped");
            None
        }
    }
}

/// The command signature of a batched record's compute pass (`draw` false:
/// the records' address into root parameter `param`, then a dispatch) or of
/// its draw (the address, then a draw), under `root`, made once.
pub(crate) fn batch_signature(root: &ID3D12RootSignature, param: u32, draw: bool) -> Option<ID3D12CommandSignature> {
    type Made = Vec<(usize, u32, bool, ID3D12RootSignature, ID3D12CommandSignature)>;
    static MADE: std::sync::Mutex<Made> = std::sync::Mutex::new(Vec::new());
    let key = windows::core::Interface::as_raw(root) as usize;
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((.., s)) = made.iter().find(|(k, p, d, ..)| (*k, *p, *d) == (key, param, draw)) {
        return Some(s.clone());
    }
    let arguments = [
        D3D12_INDIRECT_ARGUMENT_DESC {
            Type: D3D12_INDIRECT_ARGUMENT_TYPE_UNORDERED_ACCESS_VIEW,
            Anonymous: D3D12_INDIRECT_ARGUMENT_DESC_0 {
                UnorderedAccessView: D3D12_INDIRECT_ARGUMENT_DESC_0_4 { RootParameterIndex: param },
            },
        },
        D3D12_INDIRECT_ARGUMENT_DESC {
            Type: if draw { D3D12_INDIRECT_ARGUMENT_TYPE_DRAW } else { D3D12_INDIRECT_ARGUMENT_TYPE_DISPATCH },
            ..Default::default()
        },
    ];
    let desc = D3D12_COMMAND_SIGNATURE_DESC {
        ByteStride: crate::indirect::BATCH_RECORD_BYTES as u32,
        NumArgumentDescs: arguments.len() as u32,
        pArgumentDescs: arguments.as_ptr(),
        NodeMask: 0,
    };
    let mut signature: Option<ID3D12CommandSignature> = None;
    // SAFETY: a description of two arguments under `root`, which has `param`.
    let r = unsafe { crate::host::host()?.device.CreateCommandSignature(&desc, root, &mut signature) };
    match (r, signature) {
        (Ok(()), Some(s)) => {
            made.push((key, param, draw, root.clone(), s.clone()));
            Some(s)
        }
        (r, _) => {
            tracing::warn!(error = ?r.err(), param, draw, "mesh records: no command signature for a batched record, its draws are dropped");
            None
        }
    }
}

/// A global barrier from compute shading to compute shading (unordered
/// access both): the batch's start (`crate::indirect`
/// `mesh_records_batch_start`) before its clamps.
pub(crate) fn compute_to_compute(list: &crate::host::HostList) {
    let b = D3D12_GLOBAL_BARRIER {
        SyncBefore: D3D12_BARRIER_SYNC_COMPUTE_SHADING,
        SyncAfter: D3D12_BARRIER_SYNC_COMPUTE_SHADING,
        AccessBefore: D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
        AccessAfter: D3D12_BARRIER_ACCESS_UNORDERED_ACCESS,
    };
    let group = D3D12_BARRIER_GROUP {
        Type: D3D12_BARRIER_TYPE_GLOBAL,
        NumBarriers: 1,
        Anonymous: D3D12_BARRIER_GROUP_0 { pGlobalBarriers: &b },
    };
    // SAFETY: an open list.
    unsafe { list.list7.Barrier(&[group]) };
}

/// Batches run and the executions in them, and those whose clamp could not be
/// recorded (dropped), for a line every 1,000 batches.
static BATCHES: [std::sync::atomic::AtomicU64; 3] = [const { std::sync::atomic::AtomicU64::new(0) }; 3];

/// A batch of `n` executions ran, `dropped` of them without a clamp.
pub(crate) fn batched(n: usize, dropped: usize) {
    use std::sync::atomic::Ordering::Relaxed;
    let b = BATCHES[0].fetch_add(1, Relaxed) + 1;
    let all = BATCHES[1].fetch_add(n as u64, Relaxed) + n as u64;
    let lost = BATCHES[2].fetch_add(dropped as u64, Relaxed) + dropped as u64;
    if b == 1 || b % 20_000 == 0 {
        tracing::info!(batches = b, executions = all, without_a_clamp = lost, "mesh records: batches run so far");
    }
}

/// A UAV barrier on the records' buffer.
pub(crate) fn barrier(list: &ID3D12GraphicsCommandList, r: &Records) {
    let b = D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            UAV: std::mem::ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER {
                // SAFETY: a borrowed pointer the barrier never releases.
                pResource: unsafe { std::mem::transmute_copy(&r.buffer) },
            }),
        },
    };
    // SAFETY: an open list; the buffer lives as long as the process.
    unsafe { list.ResourceBarrier(&[b]) };
}

/// Whether the title's sets of the stencil reference and of the topology leave the gathered
/// mesh executions gathered (`LARP_MESH_BATCH_STATE`, on unless `0` / `off`). Each closed the
/// batch before: on an RX 5700 XT in the street the title set the stencil reference between
/// mesh executions some 220 times a frame, of 460 batches, which ran some 12 executions each
/// of the 32 a batch may hold, each batch with its four barriers. A gathered execution keeps
/// the reference it was gathered with and its draw sets it again (`crate::draw` `flush_mesh`);
/// the records are drawn as triangle lists whatever the title's topology, which is set again
/// behind the batch. `0` closes the batch at each, as before.
///
/// `LARP_MESH_BATCH_STATE_ALTERNATE=<n>`: on and off by turns every `n` frame-rate windows,
/// the line after the frame-rate line saying which the finished window used
/// ([`batch_state_window`]): "mesh batch state window: new" or "old". Safe at any moment: an
/// execution keeps its reference either way, and a set with it off closes the batch first.
pub(crate) fn batch_state() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    crate::perf_flags::env_bool(&ON, "LARP_MESH_BATCH_STATE", "mesh records: stencil and topology sets leave a batch gathered")
        && (!BATCH_STATE_OFF.load(std::sync::atomic::Ordering::Relaxed) || alternate_only().is_some())
}

/// Whether batches overlap (`LARP_MESH_BATCH_OVERLAP=1`, off by default; with the
/// precise barriers only, `LARP_MESH_RECORDS_SYNC`): the records' buffer in two halves, a batch
/// that waits for all the work before it writing the first, the next batch of the list the
/// second without that wait, so its clamps and compute passes run while the draws of the batch
/// before it do (`crate::draw` `State::flush_mesh`). Half the waits between batches, and half
/// the ring a batch has; a batch with no room left runs its last records empty, which the frame
/// report says.
pub(crate) fn batch_overlap() -> bool {
    overlap_wanted() && !(alternate_only() == Some("overlap") && BATCH_STATE_OFF.load(std::sync::atomic::Ordering::Relaxed))
}

/// `LARP_MESH_BATCH_OVERLAP=1` ([`batch_overlap`] without the alternate's windows). Off by
/// default: measured on an RX 5700 XT in the street, on and off by turns, by the card's time per
/// thousand draws (the scene's draws went from 3,000 to 9,600 a frame, which plain fps follows):
/// +8.8% (worse, 13 pairs, 64 MiB halves, some records ran empty) and -0.6% (12 pairs, 96 MiB
/// halves): no gain; the driver seems to wait between the batches all the same.
fn overlap_wanted() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var("LARP_MESH_BATCH_OVERLAP").is_ok_and(|v| matches!(v.trim(), "1" | "on" | "true"));
        if on {
            tracing::info!("mesh records: batches overlap, in two halves of the records' buffer (LARP_MESH_BATCH_OVERLAP)");
        }
        on
    })
}

/// Batches that waited and that overlapped the one before ([`batch_overlap`]), for the report.
static OVERLAPS: [std::sync::atomic::AtomicU64; 2] = [const { std::sync::atomic::AtomicU64::new(0) }; 2];

/// A batch started: `skipped`, without waiting for the batch before.
pub(crate) fn overlapped(skipped: bool) {
    OVERLAPS[usize::from(skipped)].fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// `LARP_MESH_ALTERNATE_ONLY=direct` (or `size`, which `LARP_MESH_RECORDS_BATCH_ALT` implies):
/// `LARP_MESH_BATCH_STATE_ALTERNATE` turns that one alone off and on, the others staying on.
fn alternate_only() -> Option<&'static str> {
    static ONLY: OnceLock<Option<&'static str>> = OnceLock::new();
    *ONLY.get_or_init(|| match std::env::var("LARP_MESH_ALTERNATE_ONLY").ok().as_deref().map(str::trim) {
        Some("direct") => Some("direct"),
        Some("overlap") => Some("overlap"),
        Some("size") => Some("size"),
        Some("noraster") => Some("noraster"),
        Some("merge") => Some("merge"),
        _ => std::env::var_os("LARP_MESH_RECORDS_BATCH_ALT").is_some().then_some("size"),
    })
}

/// Whether the title's direct mesh dispatches (`DispatchMesh`) with a pipeline run as records
/// are gathered into the list's batch as indirect executions of one record, their group count
/// written into the list's upload scratch where the clamp reads a record
/// (`LARP_MESH_BATCH_DIRECT`, on unless `0` / `off`). Each ran at once before, in parts with
/// their own barriers, and closed the batch: in the street on an RX 5700 XT, once the stencil
/// sets no longer did ([`batch_state`]), some 47 of 235 batches a frame. A dispatch of more
/// groups than a record runs (`crate::indirect::most_record_groups`) runs at once as before.
pub(crate) fn batch_direct() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    crate::perf_flags::env_bool(&ON, "LARP_MESH_BATCH_DIRECT", "mesh records: direct mesh dispatches gathered into the batch")
        && !(alternate_only() == Some("direct") && BATCH_STATE_OFF.load(std::sync::atomic::Ordering::Relaxed))
}

/// A measurement only (`LARP_MESH_ALTERNATE_ONLY=noraster` with
/// `LARP_MESH_BATCH_STATE_ALTERNATE=<n>`): in the "new" windows the batched records' draws run
/// under an empty scissor, so the card runs their vertices and primitives but shades no pixel
/// (the meshes are not seen then); the card's time against the "old" windows says what their
/// pixels cost.
pub(crate) fn batch_no_raster() -> bool {
    alternate_only() == Some("noraster") && !BATCH_STATE_OFF.load(std::sync::atomic::Ordering::Relaxed)
}

/// Whether a batch's neighbouring executions of one pipeline with the same root arguments (and
/// stencil reference) run as one `ExecuteIndirect` of as many commands (`LARP_MESH_BATCH_MERGE=1`,
/// off by default): their arguments lie one after the other in the list's scratch, so a
/// call of N commands reads the same as N calls of one, without the card's turn between them.
/// Measured on an RX 5700 XT in the street with no pixels of the draws
/// (`LARP_MESH_ALTERNATE_ONLY=noraster`), the records' draws still took 70% of their time; with
/// this on and off by turns (8 pairs) a fifth of the draws' calls were merged (the compute passes'
/// none: their root arguments differ) and the card's time per thousand draws stayed the same
/// (+1.0%). No gain, so off.
pub(crate) fn batch_merge() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_MESH_BATCH_MERGE").is_ok_and(|v| matches!(v.trim(), "1" | "on" | "true")))
        && !(alternate_only() == Some("merge") && BATCH_STATE_OFF.load(std::sync::atomic::Ordering::Relaxed))
}

/// Executions of the batches (0: compute, 1: draws) and the calls they ran in, this window.
static MERGES: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

/// `items` executions ran in `calls` calls (`draw`: the draws, else the compute passes).
pub(crate) fn merged(draw: bool, items: u64, calls: u64) {
    let at = usize::from(draw) * 2;
    MERGES[at].fetch_add(items, std::sync::atomic::Ordering::Relaxed);
    MERGES[at + 1].fetch_add(calls, std::sync::atomic::Ordering::Relaxed);
}

/// The "old" windows of `LARP_MESH_BATCH_STATE_ALTERNATE`.
static BATCH_STATE_OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// After the frame-rate line: which the window used, and the change for the next.
/// What the mesh records' draws read of the vertices their compute passes write, a draw a
/// pipeline (`LARP_MESH_PRUNE_REPORT=1`, a measure only): draws, a group's vertex bytes written
/// and read summed over them, and the draws of pipelines with no pixel stage.
static PRUNE: [std::sync::atomic::AtomicU64; 4] = [const { std::sync::atomic::AtomicU64::new(0) }; 4];

fn prune_report() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_MESH_PRUNE_REPORT").is_ok_and(|v| v.trim() == "1"))
}

/// [`PRUNE`]: one mesh records draw of a pipeline whose groups write `all` vertex bytes, of
/// which the draw reads `read`; `depth` with no pixel stage.
pub(crate) fn prune_count((all, read, depth): (u32, u32, bool)) {
    if !prune_report() {
        return;
    }
    use std::sync::atomic::Ordering::Relaxed;
    PRUNE[0].fetch_add(1, Relaxed);
    PRUNE[1].fetch_add(u64::from(all), Relaxed);
    PRUNE[2].fetch_add(u64::from(read), Relaxed);
    PRUNE[3].fetch_add(u64::from(depth), Relaxed);
}

pub(crate) fn batch_state_window() {
    {
        use std::sync::atomic::Ordering::Relaxed;
        let p: [u64; 4] = std::array::from_fn(|i| PRUNE[i].swap(0, Relaxed));
        if p[0] > 0 {
            tracing::info!(
                draws = p[0],
                depth_only = p[3],
                written_kib = p[1] / 1024,
                read_kib = p[2] / 1024,
                read_pct = p[2] * 100 / p[1].max(1),
                "mesh records this window: a group's vertex bytes written and read, summed over the draws (LARP_MESH_PRUNE_REPORT)"
            );
        }
    }
    use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
    static N: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();
    static WINDOWS: AtomicU64 = AtomicU64::new(0);
    let n = *N.get_or_init(|| {
        let n = std::env::var("LARP_MESH_BATCH_STATE_ALTERNATE").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|&n| n >= 1);
        if let Some(n) = n {
            tracing::info!(windows = n, "mesh batch state: on and off by turns (LARP_MESH_BATCH_STATE_ALTERNATE)");
        }
        n
    });
    let (waited, skipped) = (OVERLAPS[0].swap(0, Relaxed), OVERLAPS[1].swap(0, Relaxed));
    if skipped > 0 {
        tracing::info!(waited, overlapped = skipped, "mesh batches this window: that waited, that overlapped the batch before (LARP_MESH_BATCH_OVERLAP)");
    }
    let m: [u64; 4] = std::array::from_fn(|i| MERGES[i].swap(0, Relaxed));
    if m[0] > 0 {
        tracing::info!(compute = m[0], compute_calls = m[1], draws = m[2], draw_calls = m[3], "mesh batches this window: executions and the calls they ran in (LARP_MESH_BATCH_MERGE)");
    }
    let Some(n) = n else { return };
    let off = BATCH_STATE_OFF.load(Relaxed);
    tracing::info!("mesh batch state window: {}", if off { "old" } else { "new" });
    if WINDOWS.fetch_add(1, Relaxed) + 1 >= n {
        WINDOWS.store(0, Relaxed);
        BATCH_STATE_OFF.store(!off, Relaxed);
    }
}
