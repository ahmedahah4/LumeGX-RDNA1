//! What the draws of batched mesh records run for nothing (`LARP_MESH_WASTE=1`, a measure only).
//!
//! A mesh program run as records (`crate::meshrecords`) is drawn as
//! `DrawInstanced(max_primitives * 3, groups)`: every group runs the vertex shader for its
//! program's most primitives, whatever it declared (`SetMeshOutputCounts`), and a corner past
//! the declared count, or of a primitive the program culled (its three indices 0), gets a NaN
//! position the rasterizer drops. So a group that declares no primitive costs as much vertex
//! work as a full one. This pass, after a batch's compute passes and before its draws, reads
//! each group's record header and indices and counts, into words 11 to 15 of the list's budget
//! (`crate::host` `HostList::budget`): groups, groups that declared no primitive, primitives
//! declared, primitives the draws ran (the most a group has, a group), and declared ones culled.
//! The frame report says them; nothing is drawn differently.

use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::Win32::Graphics::Direct3D12::*;
use windows::core::s;

use crate::host::{HostList, host};

const SOURCE: &str = r#"
cbuffer Item : register(b0) {
    uint rb;
    uint max_prims;
    uint base_lo;
    uint base_hi;
};
StructuredBuffer<uint> args : register(t0);
RWStructuredBuffer<uint> records : register(u0);
RWStructuredBuffer<uint> budget : register(u1);

[numthreads(64, 1, 1)]
void main(uint3 tid : SV_GroupThreadID) {
    uint lo = args[0];
    uint hi = args[1];
    uint n = args[2];
    if (n == 0u || hi != base_hi || lo < base_lo) { return; }
    uint first = (lo - base_lo) / 4u;
    uint groups = 0u, empty = 0u, declared = 0u, culled = 0u;
    for (uint g = tid.x; g < n; g += 64u) {
        uint at = first + g * (rb / 4u);
        uint prims = min(records[at + 1u], max_prims);
        groups += 1u;
        if (prims == 0u) { empty += 1u; }
        declared += prims;
        for (uint p = 0u; p < prims; p++) {
            if (records[at + 4u + p] == 0u) { culled += 1u; }
        }
    }
    uint was;
    if (groups > 0u) {
        InterlockedAdd(budget[11], groups, was);
        InterlockedAdd(budget[12], empty, was);
        InterlockedAdd(budget[13], declared, was);
        InterlockedAdd(budget[14], groups * max_prims, was);
        InterlockedAdd(budget[15], culled, was);
    }
}
"#;

struct Pass {
    root: ID3D12RootSignature,
    pso: ID3D12PipelineState,
}

/// Whether the measure is on: `LARP_MESH_WASTE=1`, or `LARP_MESH_WASTE=after:<path>`, from when
/// that file exists on (looked for at each frame report), so a profiler capture taken before
/// it sees no pass of ours.
pub(crate) fn on() -> bool {
    ARMED.load(std::sync::atomic::Ordering::Relaxed) && {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| {
            tracing::info!("mesh records: what the batched draws run for nothing is counted (LARP_MESH_WASTE)");
            true
        })
    }
}

/// Whether [`on`] is: set at the first report when `LARP_MESH_WASTE=1`, or when its file exists.
static ARMED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Looks for `LARP_MESH_WASTE`'s file (at each frame report).
fn arm() {
    use std::sync::atomic::Ordering::Relaxed;
    if ARMED.load(Relaxed) {
        return;
    }
    static WANT: std::sync::OnceLock<Option<Option<std::path::PathBuf>>> = std::sync::OnceLock::new();
    let want = WANT.get_or_init(|| match std::env::var("LARP_MESH_WASTE").ok().as_deref().map(str::trim) {
        Some("1" | "on" | "true") => Some(None),
        Some(v) => v.strip_prefix("after:").map(|p| Some(std::path::PathBuf::from(p))),
        None => None,
    });
    match want {
        Some(None) => ARMED.store(true, Relaxed),
        Some(Some(path)) if path.exists() => ARMED.store(true, Relaxed),
        _ => {}
    }
}

fn pass() -> Option<&'static Pass> {
    static MADE: std::sync::OnceLock<Option<Pass>> = std::sync::OnceLock::new();
    MADE.get_or_init(|| match make() {
        Ok(p) => Some(p),
        Err(e) => {
            tracing::warn!(error = %e, "mesh waste: no pass, nothing counted");
            None
        }
    })
    .as_ref()
}

fn make() -> windows::core::Result<Pass> {
    let device = &host().ok_or_else(windows::core::Error::empty)?.device;
    let mut code: Option<ID3DBlob> = None;
    let mut errors: Option<ID3DBlob> = None;
    // SAFETY: the source and names live through the call; out pointers ours.
    let compiled = unsafe {
        D3DCompile(SOURCE.as_ptr().cast(), SOURCE.len(), s!("meshwaste"), None, None, s!("main"), s!("cs_5_1"), 0, 0, &mut code, Some(&mut errors))
    };
    if let Err(e) = compiled {
        if let Some(errors) = errors {
            // SAFETY: the blob's own bytes.
            let text = unsafe { std::slice::from_raw_parts(errors.GetBufferPointer().cast::<u8>(), errors.GetBufferSize()) };
            tracing::warn!("mesh waste: its shader did not compile: {}", String::from_utf8_lossy(text));
        }
        return Err(e);
    }
    let code = code.ok_or_else(windows::core::Error::empty)?;
    let root = crate::host::root_signature_from_params(
        device,
        &[
            crate::host::root_param_constants(0, 4),
            crate::host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_SRV, 0),
            crate::host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, 0),
            crate::host::root_param_descriptor(D3D12_ROOT_PARAMETER_TYPE_UAV, 1),
        ],
    )?;
    // SAFETY: the blob's own bytes.
    unsafe {
        let bytes = std::slice::from_raw_parts(code.GetBufferPointer().cast::<u8>(), code.GetBufferSize());
        let pso = device.CreateComputePipelineState(&D3D12_COMPUTE_PIPELINE_STATE_DESC {
            pRootSignature: std::mem::transmute_copy(&root),
            CS: D3D12_SHADER_BYTECODE { pShaderBytecode: bytes.as_ptr().cast(), BytecodeLength: bytes.len() },
            ..Default::default()
        })?;
        Ok(Pass { root, pso })
    }
}

/// Records, after a batch's compute passes, the count of each item's groups: `items` are the
/// arguments' places the clamp wrote (`crate::indirect` `mesh_records_batch_args`) with the
/// item's bytes a record and most primitives. Its own compute pipeline and root signature are
/// bound; a barrier from compute to compute comes before it.
pub(crate) fn count(list: &HostList, records: &crate::meshrecords::Records, items: &[(ID3D12Resource, u64, u32, u32)]) {
    let (Some(p), Some(budget)) = (pass(), list.budget()) else {
        return;
    };
    crate::meshrecords::compute_to_compute(list);
    // SAFETY: an open list; our root signature and pipeline; live buffers (the arguments'
    // places are the list's scratch, the records' buffer lives as long as the process).
    unsafe {
        let l = &list.list;
        l.SetComputeRootSignature(&p.root);
        l.SetPipelineState(&p.pso);
        l.SetComputeRootUnorderedAccessView(2, records.gpu);
        l.SetComputeRootUnorderedAccessView(3, budget);
        for (res, at, rb, max_prims) in items {
            let constants = [*rb, *max_prims, records.gpu as u32, (records.gpu >> 32) as u32];
            l.SetComputeRoot32BitConstants(0, 4, constants.as_ptr().cast(), 0);
            l.SetComputeRootShaderResourceView(1, res.GetGPUVirtualAddress() + at);
            l.Dispatch(1, 1, 1);
        }
    }
}

/// The words a list's run counted ([`count`]): groups, empty groups, primitives declared,
/// primitives drawn, declared ones culled.
pub(crate) static COUNTED: [std::sync::atomic::AtomicU64; 5] = [const { std::sync::atomic::AtomicU64::new(0) }; 5];

/// The frame report's line.
pub(crate) fn report(frames: f64) {
    use std::sync::atomic::Ordering::Relaxed;
    arm();
    if !on() {
        return;
    }
    let [groups, empty, declared, drawn, culled] = [0, 1, 2, 3, 4].map(|i| COUNTED[i].swap(0, Relaxed) as f64);
    if groups == 0.0 {
        return;
    }
    let kept = declared - culled;
    tracing::info!(
        "mesh waste: {:.0} groups a frame, {:.1}% declared no primitive; {:.0} primitives drawn a frame, {:.1}% of them past the declared count, {:.1}% culled by the program, {:.1}% kept",
        groups / frames,
        empty / groups * 100.0,
        drawn / frames,
        (drawn - declared) / drawn * 100.0,
        culled / drawn * 100.0,
        kept / drawn * 100.0,
    );
}
