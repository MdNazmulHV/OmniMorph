use crate::format_graph::{solve_conversion_path, ConversionPath, GraphError};
use crate::tools::{get_tool_by_slug, ToolDefinition, WorkerPool};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum RoutingError {
    #[error("Security quarantine rejected input: {0}")]
    SecurityRejected(String),
    #[error("Requested tool slug '{0}' does not exist")]
    UnknownTool(String),
    #[error("Format graph error: {0}")]
    Graph(#[from] GraphError),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", content = "reason", rename_all = "snake_case")]
pub enum SecurityVerdict {
    Clean,
    Blocked(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientCapabilities {
    pub cross_origin_isolated: bool,
    pub webgpu_available: bool,
    /// Detected via navigator.deviceMemory (defaults to 4.0 if unavailable)
    pub device_memory_gb: f32,
    pub companion_daemon_connected: bool,
    pub daemon_binaries: HashSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingRequest {
    pub file_bytes: u64,
    pub source_ext: String,
    pub target_ext: Option<String>,
    pub explicit_tool_slug: Option<String>,
    pub security_verdict: SecurityVerdict,
    pub client: ClientCapabilities,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "plane", rename_all = "snake_case")]
pub enum ExecutionPlan {
    /// Plane 0: Executes 100% locally in Browser Web Worker (Rust WASM + OPFS), $0 server cost
    BrowserEdge {
        wasm_memory_budget_bytes: u64,
        estimated_peak_bytes: u64,
        steps: Vec<PlannedStep>,
    },
    /// Plane 1.5: Dispatches to local omnimorphd workstation daemon on 127.0.0.1:48920
    LocalDaemon {
        endpoint: String,
        steps: Vec<PlannedStep>,
    },
    /// Plane 2: Dispatches to stateless Control Plane & BullMQ worker fleet
    ServerWorker {
        primary_pool: WorkerPool,
        steps: Vec<PlannedStep>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlannedStep {
    pub step_index: usize,
    pub tool_slug: String,
    pub from_ext: String,
    pub to_ext: String,
    pub pool: WorkerPool,
    pub required_binary: Option<String>,
}

/// Computes a safe WASM linear memory ceiling based on device RAM so mobile/low-RAM tabs never OOM.
pub fn compute_wasm_heap_ceiling(device_memory_gb: f32) -> u64 {
    if device_memory_gb <= 2.0 {
        384 * 1024 * 1024 // 384 MB
    } else if device_memory_gb <= 4.0 {
        640 * 1024 * 1024 // 640 MB
    } else if device_memory_gb <= 8.0 {
        1_280 * 1024 * 1024 // 1.25 GB
    } else {
        1_800 * 1024 * 1024 // 1.80 GB hard WASM32 ceiling
    }
}

pub fn route_execution(req: &RoutingRequest) -> Result<ExecutionPlan, RoutingError> {
    // Rule 1: Immediate Zero-Trust Security Quarantine check
    if let SecurityVerdict::Blocked(reason) = &req.security_verdict {
        return Err(RoutingError::SecurityRejected(reason.clone()));
    }

    // Resolve step chain (either explicit single tool or Dijkstra multi-hop format path)
    let resolved_tools: Vec<(&'static ToolDefinition, String, String)> = if let Some(slug) =
        &req.explicit_tool_slug
    {
        let tool = get_tool_by_slug(slug).ok_or_else(|| RoutingError::UnknownTool(slug.clone()))?;
        let dst = req
            .target_ext
            .clone()
            .or_else(|| tool.output_exts.first().cloned())
            .unwrap_or_else(|| req.source_ext.clone());
        vec![(tool, req.source_ext.clone(), dst)]
    } else {
        let target = req.target_ext.as_deref().unwrap_or(&req.source_ext);
        let path: ConversionPath = solve_conversion_path(&req.source_ext, target, 4)?;
        let mut list = Vec::with_capacity(path.hops.len());
        for hop in path.hops {
            let tool = get_tool_by_slug(&hop.tool_slug)
                .ok_or_else(|| RoutingError::UnknownTool(hop.tool_slug.clone()))?;
            list.push((tool, hop.from_ext, hop.to_ext));
        }
        list
    };

    let steps: Vec<PlannedStep> = resolved_tools
        .iter()
        .enumerate()
        .map(|(idx, (tool, f_ext, t_ext))| PlannedStep {
            step_index: idx,
            tool_slug: tool.slug.clone(),
            from_ext: f_ext.clone(),
            to_ext: t_ext.clone(),
            pool: tool.pool,
            required_binary: tool.required_binary.clone(),
        })
        .collect();

    // Rule 2: Plane 0 (Browser Edge WASM) evaluation
    let wasm_ceiling = compute_wasm_heap_ceiling(req.client.device_memory_gb);
    let max_multiplier = resolved_tools
        .iter()
        .map(|(t, _, _)| t.memory_multiplier)
        .fold(1.0_f32, f32::max);
    let estimated_peak_bytes = ((req.file_bytes as f64) * (max_multiplier as f64)) as u64;

    let all_wasm_compatible = resolved_tools.iter().all(|(t, _, _)| t.wasm_compatible);
    if all_wasm_compatible
        && req.client.cross_origin_isolated
        && estimated_peak_bytes <= wasm_ceiling
    {
        return Ok(ExecutionPlan::BrowserEdge {
            wasm_memory_budget_bytes: wasm_ceiling,
            estimated_peak_bytes,
            steps,
        });
    }

    // Rule 3: Plane 1.5 (Local Rust Companion Daemon omnimorphd) evaluation
    if req.client.companion_daemon_connected {
        let daemon_has_all_bins = resolved_tools
            .iter()
            .all(|(t, _, _)| match &t.required_binary {
                Some(bin) => req.client.daemon_binaries.contains(bin),
                None => true,
            });
        if daemon_has_all_bins {
            return Ok(ExecutionPlan::LocalDaemon {
                endpoint: "http://127.0.0.1:48920".to_string(),
                steps,
            });
        }
    }

    // Rule 4: Plane 2 (Cloud / Self-Hosted BullMQ Worker Fleet)
    let primary_pool = steps.first().map(|s| s.pool).unwrap_or(WorkerPool::System);

    Ok(ExecutionPlan::ServerWorker {
        primary_pool,
        steps,
    })
}
