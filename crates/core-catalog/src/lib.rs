pub mod codegen;
pub mod cost_router;
pub mod format_graph;
pub mod mime;
pub mod presets;
pub mod tools;

#[cfg(test)]
mod tests {
    use super::*;
    use cost_router::{
        route_execution, ClientCapabilities, ExecutionPlan, RoutingError, RoutingRequest,
        SecurityVerdict,
    };
    use format_graph::{reachable_targets, solve_conversion_path};
    use mime::{ext_to_mime, mime_to_ext, normalize_ext};
    use std::collections::HashSet;
    use tools::{all_tools, get_tool_by_slug};

    #[test]
    fn verify_catalog_size_and_zero_em_dashes() {
        let tools = all_tools();
        assert!(
            tools.len() >= 220,
            "Expected at least 220 tools, got {}",
            tools.len()
        );

        let mut seen_slugs = HashSet::new();
        for tool in tools {
            assert!(
                seen_slugs.insert(&tool.slug),
                "Duplicate tool slug found: {}",
                tool.slug
            );
            assert!(
                !tool.title.contains('\u{2014}') && !tool.description.contains('\u{2014}'),
                "Em dash forbidden in tool UI metadata: {}",
                tool.slug
            );
        }
    }

    #[test]
    fn verify_mime_bidirectional_lookup() {
        assert_eq!(normalize_ext(".JPEG"), "jpg");
        assert_eq!(ext_to_mime("avif"), "image/avif");
        assert_eq!(mime_to_ext("application/x-tgsticker"), Some("tgs"));
        assert_eq!(mime_to_ext("model/gltf-binary"), Some("glb"));
    }

    #[test]
    fn verify_dijkstra_direct_and_multihop_paths() {
        // Direct 1-hop image conversion
        let direct = solve_conversion_path("png", "webp", 4).expect("png -> webp should resolve");
        assert_eq!(direct.hops.len(), 1);
        assert_eq!(direct.hops[0].tool_slug, "convert-png-to-webp");

        // Multi-hop synthesis: drawio -> pdf -> docx
        let multihop =
            solve_conversion_path("drawio", "docx", 4).expect("drawio -> docx should synthesize");
        assert_eq!(multihop.hops.len(), 2);
        assert_eq!(multihop.hops[0].to_ext, "pdf");
        assert_eq!(multihop.hops[1].to_ext, "docx");

        // Direct 3D: mesh-convert already handles fbx -> obj in one hop,
        // so Dijkstra must not invent a longer fbx -> glb -> obj chain.
        let mesh_hop = solve_conversion_path("fbx", "obj", 4).expect("fbx -> obj should resolve");
        assert_eq!(mesh_hop.hops.len(), 1);
        assert_eq!(mesh_hop.hops[0].tool_slug, "mesh-convert");
        assert_eq!(mesh_hop.hops[0].to_ext, "obj");

        let targets = reachable_targets("drawio", 3);
        assert!(targets.contains(&"docx".to_string()));
    }

    #[test]
    fn verify_tri_plane_cost_router() {
        let base_client = ClientCapabilities {
            cross_origin_isolated: true,
            webgpu_available: true,
            device_memory_gb: 8.0,
            companion_daemon_connected: false,
            daemon_binaries: HashSet::new(),
        };

        // 1. Security block takes immediate precedence
        let blocked = route_execution(&RoutingRequest {
            file_bytes: 1024,
            source_ext: "png".to_string(),
            target_ext: Some("webp".to_string()),
            explicit_tool_slug: None,
            security_verdict: SecurityVerdict::Blocked("Pixel bomb detected".to_string()),
            client: base_client.clone(),
        });
        assert!(matches!(blocked, Err(RoutingError::SecurityRejected(_))));

        // 2. Small image routes to Plane 0 Browser Edge WASM ($0)
        let edge_plan = route_execution(&RoutingRequest {
            file_bytes: 5 * 1024 * 1024, // 5 MB
            source_ext: "png".to_string(),
            target_ext: Some("webp".to_string()),
            explicit_tool_slug: None,
            security_verdict: SecurityVerdict::Clean,
            client: base_client.clone(),
        })
        .expect("Should route to BrowserEdge");
        assert!(matches!(edge_plan, ExecutionPlan::BrowserEdge { .. }));

        // 3. Large 500 MB image exceeds WASM heap -> routes to LocalDaemon when connected
        let mut daemon_bins = HashSet::new();
        daemon_bins.insert("ffmpeg".to_string());
        let daemon_client = ClientCapabilities {
            companion_daemon_connected: true,
            daemon_binaries: daemon_bins,
            ..base_client.clone()
        };
        let daemon_plan = route_execution(&RoutingRequest {
            file_bytes: 250 * 1024 * 1024,
            source_ext: "mp4".to_string(),
            target_ext: Some("webm".to_string()),
            explicit_tool_slug: None,
            security_verdict: SecurityVerdict::Clean,
            client: daemon_client,
        })
        .expect("Should route to LocalDaemon");
        assert!(matches!(daemon_plan, ExecutionPlan::LocalDaemon { .. }));

        // 4. Without daemon, video routes to Plane 2 ServerWorker
        let cloud_plan = route_execution(&RoutingRequest {
            file_bytes: 250 * 1024 * 1024,
            source_ext: "mp4".to_string(),
            target_ext: Some("webm".to_string()),
            explicit_tool_slug: None,
            security_verdict: SecurityVerdict::Clean,
            client: base_client,
        })
        .expect("Should route to ServerWorker");
        assert!(matches!(cloud_plan, ExecutionPlan::ServerWorker { .. }));
        assert!(get_tool_by_slug("pdf-merge").is_some());
    }
}
