use crate::mime::normalize_ext;
use crate::tools::{all_tools, ToolDefinition};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet, VecDeque};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum GraphError {
    #[error("Source format '{0}' is unknown or has no outgoing conversion tools")]
    UnsupportedSourceFormat(String),
    #[error("No conversion path exists from '{from}' to '{to}' within {max_hops} hops")]
    NoConversionPath {
        from: String,
        to: String,
        max_hops: usize,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversionHop {
    pub step_index: usize,
    pub tool_slug: String,
    pub tool_title: String,
    pub from_ext: String,
    pub to_ext: String,
    pub edge_weight: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversionPath {
    pub source_ext: String,
    pub target_ext: String,
    pub total_weight: u32,
    pub hops: Vec<ConversionHop>,
}

#[derive(Clone)]
struct GraphEdge {
    to_ext: String,
    weight: u32,
    tool: &'static ToolDefinition,
}

static ADJACENCY_LIST: Lazy<HashMap<String, Vec<GraphEdge>>> = Lazy::new(|| {
    let mut adj: HashMap<String, Vec<GraphEdge>> = HashMap::new();
    for tool in all_tools() {
        // Same-format utility tools (for example an EXIF scrubber that accepts
        // and returns jpg/png/webp) are not format converters. Penalise their
        // cross-format edges so a dedicated convert-<src>-to-<dst> tool wins.
        let same_format_utility = tool.input_exts.len() == tool.output_exts.len()
            && tool
                .input_exts
                .iter()
                .all(|ext| tool.output_exts.contains(ext));
        let penalty = if same_format_utility { 10 } else { 0 };
        for src in &tool.input_exts {
            for dst in &tool.output_exts {
                if src == dst {
                    continue;
                }
                adj.entry(src.clone()).or_default().push(GraphEdge {
                    to_ext: dst.clone(),
                    weight: tool.edge_weight + penalty,
                    tool,
                });
            }
        }
    }
    // Sort edges deterministically by lowest weight, then prefer WASM-compatible tools
    for edges in adj.values_mut() {
        edges.sort_by(|a, b| {
            a.weight
                .cmp(&b.weight)
                .then_with(|| b.tool.wasm_compatible.cmp(&a.tool.wasm_compatible))
                .then_with(|| a.tool.slug.cmp(&b.tool.slug))
        });
    }
    adj
});

#[derive(Clone, Eq, PartialEq)]
struct DijkstraState {
    cost: u32,
    hops_used: usize,
    node: String,
}

impl Ord for DijkstraState {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .cmp(&self.cost)
            .then_with(|| other.hops_used.cmp(&self.hops_used))
            .then_with(|| self.node.cmp(&other.node))
    }
}

impl PartialOrd for DijkstraState {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Solves the minimum-cost conversion path between two file extensions using Dijkstra's algorithm.
/// Automatically synthesizes multi-hop chains (for example: drawio -> pdf -> docx, or fbx -> glb -> obj).
pub fn solve_conversion_path(
    from_ext: &str,
    to_ext: &str,
    max_hops: usize,
) -> Result<ConversionPath, GraphError> {
    let src = normalize_ext(from_ext);
    let dst = normalize_ext(to_ext);

    if src == dst {
        return Ok(ConversionPath {
            source_ext: src,
            target_ext: dst,
            total_weight: 0,
            hops: Vec::new(),
        });
    }

    if !ADJACENCY_LIST.contains_key(&src) {
        return Err(GraphError::UnsupportedSourceFormat(src));
    }

    let mut dist: HashMap<String, u32> = HashMap::new();
    let mut prev: HashMap<String, (String, &'static ToolDefinition, u32)> = HashMap::new();
    let mut heap = BinaryHeap::new();

    dist.insert(src.clone(), 0);
    heap.push(DijkstraState {
        cost: 0,
        hops_used: 0,
        node: src.clone(),
    });

    while let Some(DijkstraState {
        cost,
        hops_used,
        node,
    }) = heap.pop()
    {
        if node == dst {
            break;
        }
        if cost > *dist.get(&node).unwrap_or(&u32::MAX) {
            continue;
        }
        if hops_used >= max_hops {
            continue;
        }

        if let Some(edges) = ADJACENCY_LIST.get(&node) {
            for edge in edges {
                let next_cost = cost.saturating_add(edge.weight);
                if next_cost < *dist.get(&edge.to_ext).unwrap_or(&u32::MAX) {
                    dist.insert(edge.to_ext.clone(), next_cost);
                    prev.insert(edge.to_ext.clone(), (node.clone(), edge.tool, edge.weight));
                    heap.push(DijkstraState {
                        cost: next_cost,
                        hops_used: hops_used + 1,
                        node: edge.to_ext.clone(),
                    });
                }
            }
        }
    }

    let total_weight = match dist.get(&dst) {
        Some(&w) => w,
        None => {
            return Err(GraphError::NoConversionPath {
                from: src,
                to: dst,
                max_hops,
            });
        }
    };

    // Reconstruct path backwards from target to source
    let mut reversed_hops = Vec::new();
    let mut curr = dst.clone();
    while curr != src {
        let (parent, tool, weight) =
            prev.get(&curr)
                .ok_or_else(|| GraphError::NoConversionPath {
                    from: src.clone(),
                    to: dst.clone(),
                    max_hops,
                })?;
        reversed_hops.push((parent.clone(), curr.clone(), *tool, *weight));
        curr = parent.clone();
    }
    reversed_hops.reverse();

    let hops = reversed_hops
        .into_iter()
        .enumerate()
        .map(|(idx, (f_ext, t_ext, tool, weight))| ConversionHop {
            step_index: idx,
            tool_slug: tool.slug.clone(),
            tool_title: tool.title.clone(),
            from_ext: f_ext,
            to_ext: t_ext,
            edge_weight: weight,
        })
        .collect();

    Ok(ConversionPath {
        source_ext: src,
        target_ext: dst,
        total_weight,
        hops,
    })
}

/// Returns all reachable output extensions within `max_hops` for UI dropdown filtering.
pub fn reachable_targets(from_ext: &str, max_hops: usize) -> Vec<String> {
    let src = normalize_ext(from_ext);
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();

    visited.insert(src.clone());
    queue.push_back((src.clone(), 0usize));

    while let Some((node, depth)) = queue.pop_front() {
        if depth >= max_hops {
            continue;
        }
        if let Some(edges) = ADJACENCY_LIST.get(&node) {
            for edge in edges {
                if visited.insert(edge.to_ext.clone()) {
                    queue.push_back((edge.to_ext.clone(), depth + 1));
                }
            }
        }
    }

    visited.remove(&src);
    let mut targets: Vec<String> = visited.into_iter().collect();
    targets.sort();
    targets
}
