//! Live MCP request executor running natively inside the ThreadCreator Rune app.
//! Implements all 15 MCP tools (`track_get_state`, `track_get_doc`, `track_set_doc`,
//! `track_generate_preset`, `track_add_road`, `track_add_objects`, `track_update_objects`,
//! `track_edit_road`, `track_arrange_objects`, `track_history`, `track_scatter_traps`,
//! `track_remove_objects`, `track_set_view`, `track_get_ai_brief`, `track_screenshot`).

use crate::blueprint::buffers_to_obj;
use crate::catalog::{item_def, BIOMES, RANDOM_TRAP_POOL, WEATHERS, WORLD_MOODS};
use crate::editor::EditorState;
use crate::gpu_renderer::{Render3DState, SnapshotJob};
use crate::mcp::McpIncoming;
use crate::presets::analyze_arena;
use crate::road_geo::{build_geo, r2, resample_road, STEP};
use crate::road_ops::{
    cut_roads, doc_bounds, drop_points, grab_points, line_cut, merge_points, move_grabbed_by,
    mover_apply, mover_begin, outside_map_ids, round_corner, scatter_random_traps, solve_routes,
    straighten_pair, toggle_sharp, unmerge_points, update_all_bridges, ObjRef, Place, PointSide,
};
use crate::track::{
    apply_item_spec, apply_liquid, clean_feats, clean_points, clean_size, normalize_doc_value,
    to_num, Road, TrackItem, VALID_KINDS,
};
use crate::viewport2d::GizmoMode;
use serde_json::{json, Map, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{mpsc, Arc};

pub fn handle_mcp_request(st: &mut EditorState, req: McpIncoming) {
    let id = req.id;
    let op = req.op.as_str();
    let args = &req.args;
    let client = req.client.clone();

    // `track_screenshot` replies asynchronously right after the next GPU frame renders!
    if op == "track_screenshot" {
        match enqueue_mcp_screenshot(st, id, args) {
            Ok(()) => return,
            Err(e) => {
                st.mcp.complete(id, Err(e));
                return;
            }
        }
    }

    let outcome = dispatch_sync(st, op, args, &client);
    st.mcp.complete(id, outcome);
}

fn one_of<'a>(val: &'a str, allowed: &[&str], label: &str) -> Result<&'a str, String> {
    if allowed.contains(&val) {
        Ok(val)
    } else {
        Err(format!("{label} must be one of: {}", allowed.join(", ")))
    }
}

fn id_set(v: Option<&Value>) -> HashSet<u64> {
    v.and_then(|x| x.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| to_num(x).map(|n| n as u64))
                .collect()
        })
        .unwrap_or_default()
}

fn dispatch_sync(st: &mut EditorState, op: &str, args: &Value, client: &str) -> Result<Value, String> {
    // Automatically open a blank map tab when an AI agent mutates an empty workspace.
    if !st.tabs.has_open_tab()
        && matches!(
            op,
            "track_add_road"
                | "track_add_objects"
                | "track_update_objects"
                | "track_edit_road"
                | "track_arrange_objects"
                | "track_scatter_traps"
                | "track_remove_objects"
                | "track_set_view"
        )
    {
        st.tabs.ensure_open_tab("Untitled Map", "arena");
        st.sync_map_text_fields();
        st.mark_dirty_all();
    }

    match op {
        "track_get_state" => {
            let doc = st.doc().clone();
            let ar = analyze_arena(&doc, st.lang);
            let rt = solve_routes(&doc, &mut st.cache);
            let mut by_type: Map<String, Value> = Map::new();
            for it in &doc.items {
                let cur = by_type.get(&it.t).and_then(|v| v.as_u64()).unwrap_or(0);
                by_type.insert(it.t.clone(), json!(cur + 1));
            }
            let roads: Vec<Value> = doc
                .roads
                .iter()
                .map(|r| {
                    let g = st.cache.get(r);
                    json!({
                        "id": r.id,
                        "name": r.name,
                        "kind": r.kind,
                        "closed": r.closed,
                        "length3d": g.len3.round() as i64,
                        "points": r.pts.len(),
                        "features": r.feats.len(),
                    })
                })
                .collect();
            let bounds = doc_bounds(&doc, &mut st.cache);
            let outside = outside_map_ids(&doc, &mut st.cache);
            let tab = st.tabs.active_opt();
            let sel_id = st.selected.first().map(|o| o.id());
            Ok(json!({
                "hasOpenProject": tab.is_some(),
                "name": doc.name,
                "mode": doc.mode,
                "mood": doc.mood,
                "biome": doc.biome,
                "weather": doc.weather,
                "laps": doc.laps,
                "viewMode": if st.is_3d { "3d" } else { "2d" },
                "filePath": tab.and_then(|t| t.file_path.clone()),
                "unsavedChanges": st.tabs.is_dirty(),
                "undoSteps": tab.map(|t| t.hist.len()).unwrap_or(0),
                "redoSteps": tab.map(|t| t.fut.len()).unwrap_or(0),
                "openProjects": st.tabs.names(),
                "selectedId": sel_id,
                "roads": roads,
                "itemCount": doc.items.len(),
                "itemsByType": by_type,
                "arenaCounts": {
                    "arenas": ar.counts.arenas,
                    "spawns": ar.counts.spawns,
                    "weapons": ar.counts.weapons,
                    "heals": ar.counts.heals,
                    "traps": ar.counts.traps,
                    "portals": ar.counts.portals,
                    "easters": ar.counts.easter,
                },
                "arenaWarnings": ar.warnings,
                "shortestRoute": rt.min.map(|b| b.dist.round() as i64),
                "longestRoute": rt.max.map(|b| b.dist.round() as i64),
                "mapSize": doc.size,
                "outsideMap": outside,
                "bounds": bounds.map(|v| v.round() as i64),
            }))
        }

        "track_get_doc" => {
            let mut val = serde_json::to_value(st.doc()).map_err(|e| e.to_string())?;
            if let Some(items) = val.get_mut("items").and_then(|v| v.as_array_mut()) {
                for it in items {
                    if let Some(obj) = it.as_object_mut() {
                        obj.remove("refImageData");
                    }
                }
            }
            Ok(val)
        }

        "track_set_doc" => {
            let doc_val = args.get("doc").cloned().ok_or("doc must include roads and items arrays")?;
            let (clean, issues) = normalize_doc_value(doc_val, true)?;
            let keep_pose = st.pose;
            st.tabs.replace_doc(clean, false);
            st.selected.clear();
            st.psel.clear();
            st.sync_map_text_fields();
            st.mark_dirty_all();
            if args.get("fit_view").and_then(|v| v.as_bool()) == Some(false) {
                st.pose = keep_pose;
            } else {
                st.fit_view();
            }
            st.toast("info", format!("{client}: updated map"));
            let mut out = json!({
                "ok": true,
                "name": st.doc().name,
                "roads": st.doc().roads.len(),
                "items": st.doc().items.len(),
            });
            if !issues.is_empty() {
                out["warnings"] = json!(issues);
            }
            Ok(out)
        }

        "track_generate_preset" => {
            let preset = args.get("preset").and_then(|v| v.as_str()).unwrap_or("coliseum");
            one_of(
                preset,
                &["coliseum", "rooftop", "wasteland", "derby", "cyberlands", "blank", "blank_arena"],
                "preset",
            )?;
            let size = match args.get("map_size") {
                None => None,
                Some(v) => Some(clean_size(v).ok_or("map_size must be { w, h } in meters")?),
            };
            let custom_name = args.get("name").and_then(|v| v.as_str()).unwrap_or("");
            st.load_preset(preset, custom_name, size);
            st.toast("info", format!("{client}: {}", st.doc().name));
            Ok(json!({
                "ok": true,
                "preset": preset,
                "name": st.doc().name,
                "mode": st.doc().mode,
                "mapSize": st.doc().size,
                "roads": st.doc().roads.len(),
                "items": st.doc().items.len(),
            }))
        }

        "track_add_road" => {
            let kind = args.get("kind").and_then(|v| v.as_str()).unwrap_or("asphalt");
            one_of(kind, VALID_KINDS, "kind")?;
            let cond = match args.get("cond").and_then(|v| v.as_str()) {
                None | Some("dry") => None,
                Some(c) => {
                    one_of(c, &["dry", "wet", "ice"], "cond")?;
                    Some(c.to_string())
                }
            };
            let pts_val = args.get("pts").ok_or("pts is required")?;
            let pts = clean_points(pts_val, "new road")?;
            let mut warnings = Vec::new();
            let feats = match args.get("feats") {
                Some(fv) => clean_feats(Some(fv), &mut warnings, "new road"),
                None => Vec::new(),
            };
            let id = st.doc_mut().nid();
            let name = args
                .get("name")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("Road {}", st.doc().roads.len() + 1));
            let mut r = Road {
                id,
                name: name.clone(),
                kind: kind.to_string(),
                closed: args.get("closed").and_then(|v| v.as_bool()).unwrap_or(false),
                fill: if args.get("fill").and_then(|v| v.as_bool()).unwrap_or(false) { Some(true) } else { None },
                cond,
                pts,
                feats,
                own: None,
                step: None,
                every: None,
                speed: None,
                slow: None,
                liq: None,
                lc: None,
                low: None,
                deep: None,
                dmg: None,
                rim: None,
                auto: None,
                hz: None,
                ring: None,
                plz: None,
                e0: None,
                e1: None,
                fam: None,
                lane: None,
                grp: None,
                par: None,
                hide: None,
                lock: None,
                air: None,
                extra: Default::default(),
            };
            if r.is_wet() {
                if let Some(obj) = args.as_object() {
                    warnings.extend(apply_liquid(&mut r, obj));
                }
            }
            if r.is_ball() {
                if r.closed || !r.feats.is_empty() {
                    return Err("A ball way is never closed and has no features".into());
                }
                r.step = Some(5);
                r.every = Some(args.get("every").and_then(to_num).unwrap_or(3.0).clamp(0.5, 60.0));
                r.speed = Some(args.get("speed").and_then(to_num).unwrap_or(50.0).clamp(5.0, 200.0));
                r.fill = None;
                r.cond = None;
                for p in &mut r.pts {
                    p[3] = 3.0;
                }
                if build_geo(&r).len < 8.0 {
                    return Err("A ball way needs at least 8 m".into());
                }
                resample_road(&mut r, STEP);
            }
            for f in &mut r.feats {
                f.id = st.doc_mut().nid();
            }
            let len3 = build_geo(&r).len3.round() as i64;
            st.doc_mut().roads.push(r);
            st.commit();
            st.toast("info", format!("{client}: added road {name}"));
            let mut res = json!({ "ok": true, "id": id, "name": name, "length3d": len3 });
            if !warnings.is_empty() {
                res["warnings"] = json!(warnings);
            }
            Ok(res)
        }

        "track_add_objects" => {
            let list = args
                .get("items")
                .and_then(|v| v.as_array())
                .filter(|a| !a.is_empty())
                .ok_or("items must be a non-empty array")?;
            let mut ids = Vec::new();
            let mut skipped = Vec::new();
            let mut warnings = Vec::new();
            for (index, spec) in list.iter().enumerate() {
                let Some(t) = spec.get("t").and_then(|v| v.as_str()) else {
                    skipped.push(json!({ "index": index, "t": Value::Null, "reason": "unknown type" }));
                    continue;
                };
                if item_def(t).is_none() {
                    skipped.push(json!({ "index": index, "t": t, "reason": "unknown type" }));
                    continue;
                }
                let Some(x) = spec.get("x").and_then(to_num) else {
                    skipped.push(json!({ "index": index, "t": t, "reason": "x and y must be numbers" }));
                    continue;
                };
                let Some(y) = spec.get("y").and_then(to_num) else {
                    skipped.push(json!({ "index": index, "t": t, "reason": "x and y must be numbers" }));
                    continue;
                };
                let id = st.doc_mut().nid();
                let mut it = TrackItem::new(id, t, x, y);
                let ws = spec.as_object().map(|m| apply_item_spec(&mut it, m)).unwrap_or_default();
                for w in ws {
                    warnings.push(format!("#{index} {w}"));
                }
                if spec.get("free").and_then(|v| v.as_bool()) == Some(true) && crate::road_hold::has_tie(t) {
                    it.free = Some(true);
                } else {
                    // At ground level, or at the height asked for: a road far above does not catch it.
                    let doc = st.doc().clone();
                    let z = st.scene.item_z(&doc, &mut st.cache, &it).max(0.0);
                    let loose = it.clone();
                    it = st.attach_new(it, z, spec.get("rot").is_some());
                    if it.r.is_some() {
                        it.z_off = None;
                        let doc = st.doc().clone();
                        let d = r2(z - st.scene.item_z(&doc, &mut st.cache, &it));
                        if loose.z_off.is_some() && d.abs() >= 0.3 {
                            it.z_off = Some(d);
                        }
                    }
                }
                st.doc_mut().items.push(it);
                ids.push(id);
            }
            if ids.is_empty() {
                return Err(format!("Nothing was added: {:?}", skipped));
            }
            st.commit();
            st.toast("info", format!("{client}: added {} object(s)", ids.len()));
            let mut res = json!({ "ok": true, "added": ids.len(), "ids": ids });
            if !skipped.is_empty() {
                res["skipped"] = json!(skipped);
            }
            if !warnings.is_empty() {
                res["warnings"] = json!(warnings);
            }
            Ok(res)
        }

        "track_update_objects" => {
            let list = args
                .get("items")
                .and_then(|v| v.as_array())
                .filter(|a| !a.is_empty())
                .ok_or("items must be a non-empty array of { id, ...fields }")?;
            let mut updated = Vec::new();
            let mut not_found = Vec::new();
            let mut warnings = Vec::new();
            for spec in list {
                let Some(id) = spec.get("id").and_then(to_num).map(|n| n as u64) else {
                    not_found.push(Value::Null);
                    continue;
                };
                let Some(old) = st.doc().item(id).cloned() else {
                    not_found.push(json!(id));
                    continue;
                };
                let free = spec.get("free").and_then(|v| v.as_bool()).filter(|_| crate::road_hold::has_tie(&old.t));
                if free == Some(true) {
                    st.set_item_tie(id, false);
                }
                let (x, y) = (spec.get("x").and_then(to_num), spec.get("y").and_then(to_num));
                if x.is_some() || y.is_some() {
                    let was = st.item_place(&old);
                    let to = (x.unwrap_or(was.0), y.unwrap_or(was.1));
                    if let Some(at) = st.move_item_to(id, to.0, to.1) {
                        if (at.0 - to.0).hypot(at.1 - to.1) > 0.5 {
                            warnings.push(format!(
                                "id {id}: it is attached to a road and stands at {:.1}, {:.1}; send free: true to put it anywhere",
                                at.0, at.1
                            ));
                        }
                    }
                }
                if free == Some(false) && !st.set_item_tie(id, true) {
                    warnings.push(format!("id {id}: there is no road to attach it to"));
                }
                if let (Some(it), Some(m)) = (st.doc_mut().item_mut(id), spec.as_object()) {
                    for w in apply_item_spec(it, m) {
                        warnings.push(format!("id {id}: {w}"));
                    }
                }
                updated.push(id);
            }
            if updated.is_empty() {
                return Err(format!("No object has these ids: {:?}", not_found));
            }
            st.commit();
            st.toast("info", format!("{client}: updated {} object(s)", updated.len()));
            let mut res = json!({ "ok": true, "updated": updated.len(), "ids": updated });
            if !not_found.is_empty() {
                res["notFound"] = json!(not_found);
            }
            if !warnings.is_empty() {
                res["warnings"] = json!(warnings);
            }
            Ok(res)
        }

        "track_scatter_traps" => {
            let pool: Vec<String> = args
                .get("pool")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(|s| s.to_string()))
                        .filter(|k| item_def(k).is_some_and(|d| d.group == "trap") || k == "hazard")
                        .collect()
                })
                .filter(|v: &Vec<String>| !v.is_empty())
                .unwrap_or_else(|| RANDOM_TRAP_POOL.iter().map(|s| s.to_string()).collect());
            let count = (args.get("count").and_then(to_num).unwrap_or(12.0).round() as usize).clamp(1, 60);
            let cx = args.get("center_x").and_then(to_num);
            let cy = args.get("center_y").and_then(to_num);
            let radius = args.get("radius").and_then(to_num);
            let min_spacing = args.get("min_spacing").and_then(to_num).unwrap_or(18.0);
            let mut doc = st.doc().clone();
            let ids = scatter_random_traps(&mut doc, count, &pool, cx, cy, radius, min_spacing);
            *st.doc_mut() = doc;
            st.commit();
            st.toast("info", format!("{client}: scattered {} traps", ids.len()));
            Ok(json!({ "ok": true, "placed": ids.len(), "ids": ids }))
        }

        "track_remove_objects" => {
            let r_ids = id_set(args.get("road_ids"));
            let i_ids = id_set(args.get("item_ids"));
            let types: HashSet<String> = args
                .get("item_types")
                .and_then(|v| v.as_array())
                .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
                .unwrap_or_default();
            if r_ids.is_empty() && i_ids.is_empty() && types.is_empty() {
                return Err("Pass item_ids, road_ids or item_types".into());
            }
            let before_r = st.doc().roads.len();
            let before_i = st.doc().items.len();
            let doc = st.doc_mut();
            doc.roads.retain(|r| !r_ids.contains(&r.id));
            doc.items.retain(|i| {
                !i_ids.contains(&i.id)
                    && !types.contains(&i.t)
                    && !i.r.is_some_and(|rid| r_ids.contains(&rid))
            });
            st.selected.clear();
            st.commit();
            let rr = before_r - st.doc().roads.len();
            let ri = before_i - st.doc().items.len();
            if rr > 0 || ri > 0 {
                st.toast("info", format!("{client}: removed {rr} road(s), {ri} item(s)"));
            }
            Ok(json!({ "ok": true, "removedRoads": rr, "removedItems": ri }))
        }

        "track_edit_road" => {
            let action = args.get("action").and_then(|v| v.as_str()).ok_or("action is required")?;
            one_of(
                action,
                &[
                    "merge", "merge_last", "unmerge", "cut", "cut_lengthwise",
                    "straighten", "to_edge", "sharp", "round", "delete_points", "move",
                ],
                "action",
            )?;
            let pts_arr = args
                .get("points")
                .and_then(|v| v.as_array())
                .filter(|a| !a.is_empty())
                .ok_or("points must name at least one point")?;
            let mut places = Vec::with_capacity(pts_arr.len());
            for (n, p) in pts_arr.iter().enumerate() {
                let rid = p.get("road").and_then(to_num).map(|v| v as u64).ok_or(format!("points[{n}]: invalid road"))?;
                let idx = p.get("i").and_then(to_num).map(|v| v as usize).ok_or(format!("points[{n}]: invalid i"))?;
                let side_str = p.get("side").and_then(|v| v.as_str()).unwrap_or("middle");
                let k = PointSide::from_mcp(side_str).ok_or(format!("points[{n}]: invalid side"))?;
                let Some(r) = st.doc().road(rid) else {
                    return Err(format!("points[{n}]: no road {rid}"));
                };
                if idx >= r.pts.len() {
                    return Err(format!("points[{n}]: point {idx} out of range"));
                }
                places.push(Place { r: rid, i: idx, k });
            }

            let old_ids: HashSet<u64> = st.doc().roads.iter().map(|r| r.id).collect();
            let mut doc = st.doc().clone();
            let mut changed = false;
            match action {
                "move" => {
                    let dx = args.get("dx").and_then(to_num).unwrap_or(0.0);
                    let dy = args.get("dy").and_then(to_num).unwrap_or(0.0);
                    let dz = args.get("dz").and_then(to_num).unwrap_or(0.0);
                    let grabs = grab_points(&doc, &mut st.cache, &places, st.soft_r, st.esoft_r, false);
                    move_grabbed_by(&mut doc, &mut st.cache, &grabs, dx, dy, dz);
                    update_all_bridges(&mut doc, &mut st.cache);
                    changed = true;
                }
                "merge" | "merge_last" => {
                    changed = merge_points(&mut doc, &mut st.cache, &places, action == "merge_last", st.soft_r).is_some();
                }
                "unmerge" => {
                    changed = unmerge_points(&mut doc, &mut st.cache, &places);
                }
                "cut" => {
                    changed = cut_roads(&mut doc, &mut st.cache, &places).is_some();
                }
                "cut_lengthwise" => {
                    changed = line_cut(&mut doc, &mut st.cache, &places).is_some();
                }
                "straighten" => {
                    if places.len() == 2 {
                        changed = straighten_pair(&mut doc, &mut st.cache, places[0], places[1]).is_some();
                    }
                }
                "sharp" => {
                    changed = toggle_sharp(&mut doc, &mut st.cache, &places);
                }
                "round" => {
                    let rad = args.get("radius").and_then(to_num).unwrap_or(st.round_r).clamp(3.0, 200.0);
                    for q in &places {
                        if q.k == PointSide::Center && round_corner(&mut doc, &mut st.cache, q.r, q.i, rad).is_some() {
                            changed = true;
                        }
                    }
                }
                "delete_points" => {
                    let mut by_r: HashMap<u64, HashSet<usize>> = HashMap::new();
                    for q in &places {
                        if q.k == PointSide::Center {
                            by_r.entry(q.r).or_default().insert(q.i);
                        }
                    }
                    for (rid, set) in by_r {
                        if drop_points(&mut doc, &mut st.cache, rid, &set) {
                            changed = true;
                        }
                    }
                }
                _ => {}
            }
            if changed {
                *st.doc_mut() = doc;
                st.commit();
                st.toast("info", format!("{client}: edited road ({action})"));
            }
            let new_roads: Vec<Value> = st
                .doc()
                .roads
                .iter()
                .filter(|r| !old_ids.contains(&r.id))
                .map(|r| json!({ "id": r.id, "name": r.name, "points": r.pts.len() }))
                .collect();
            let touched: Vec<Value> = places
                .iter()
                .map(|p| p.r)
                .collect::<HashSet<_>>()
                .into_iter()
                .filter_map(|id| st.doc().road(id).map(|r| json!({ "id": r.id, "points": r.pts.len() })))
                .collect();
            Ok(json!({
                "ok": changed,
                "changed": changed,
                "newRoads": new_roads,
                "roads": touched,
            }))
        }

        "track_arrange_objects" => {
            let action = args.get("action").and_then(|v| v.as_str()).ok_or("action is required")?;
            one_of(
                action,
                &[
                    "duplicate", "move", "group", "ungroup", "parent", "unparent",
                    "lock", "unlock", "hide", "show", "ground_on", "ground_off",
                ],
                "action",
            )?;
            let ids_in = id_set(args.get("ids"));
            let objs: Vec<ObjRef> = ids_in
                .iter()
                .filter_map(|&id| {
                    if st.doc().road(id).is_some() {
                        Some(ObjRef::Road(id))
                    } else if st.doc().item(id).is_some() {
                        Some(ObjRef::Item(id))
                    } else {
                        None
                    }
                })
                .collect();
            if objs.is_empty() {
                return Err("ids must name existing roads or objects".into());
            }
            let mut result_ids: Vec<u64> = objs.iter().map(|o| o.id()).collect();
            match action {
                "move" | "duplicate" => {
                    let dx = args.get("dx").and_then(to_num).unwrap_or(0.0);
                    let dy = args.get("dy").and_then(to_num).unwrap_or(0.0);
                    let dz = args.get("dz").and_then(to_num).unwrap_or(0.0);
                    let deg = args.get("rotate").and_then(to_num).unwrap_or(0.0);
                    let target_objs = if action == "duplicate" {
                        let mut dup = Vec::new();
                        for o in &objs {
                            match *o {
                                ObjRef::Item(id) => {
                                    if let Some(mut it) = st.doc().item(id).cloned() {
                                        it.id = st.doc_mut().nid();
                                        let nid = it.id;
                                        st.doc_mut().items.push(it);
                                        dup.push(ObjRef::Item(nid));
                                    }
                                }
                                ObjRef::Road(id) => {
                                    if let Some(mut r) = st.doc().road(id).cloned() {
                                        r.id = st.doc_mut().nid();
                                        let nid = r.id;
                                        st.doc_mut().roads.push(r);
                                        dup.push(ObjRef::Road(nid));
                                    }
                                }
                            }
                        }
                        result_ids = dup.iter().map(|o| o.id()).collect();
                        dup
                    } else {
                        objs.clone()
                    };
                    let mut doc = st.doc().clone();
                    st.cache.ensure_all(&doc);
                    let iz: HashMap<u64, f64> = doc
                        .items
                        .iter()
                        .map(|i| (i.id, st.scene.item_z(&doc, &mut st.cache, i)))
                        .collect();
                    let h = mover_begin(&doc, &mut st.cache, &target_objs, None, st.soft_r, st.esoft_r, |i| {
                        iz.get(&i.id).copied().unwrap_or(0.0)
                    });
                    mover_apply(&mut doc, &mut st.cache, &h, dx, dy, dz, deg, 1.0);
                    st.hold_moved(&mut doc, &h, deg);
                    *st.doc_mut() = doc;
                }
                "parent" => {
                    let pid = args.get("parent_id").and_then(to_num).map(|v| v as u64).ok_or("parent_id required")?;
                    for o in &objs {
                        match *o {
                            ObjRef::Road(id) => if let Some(r) = st.doc_mut().road_mut(id) { r.par = Some(pid); },
                            ObjRef::Item(id) => if let Some(i) = st.doc_mut().item_mut(id) { i.par = Some(pid); },
                        }
                    }
                }
                "unparent" => {
                    for o in &objs {
                        match *o {
                            ObjRef::Road(id) => if let Some(r) = st.doc_mut().road_mut(id) { r.par = None; },
                            ObjRef::Item(id) => if let Some(i) = st.doc_mut().item_mut(id) { i.par = None; },
                        }
                    }
                }
                "lock" | "unlock" => {
                    let v = if action == "lock" { Some(true) } else { None };
                    for o in &objs {
                        match *o {
                            ObjRef::Road(id) => if let Some(r) = st.doc_mut().road_mut(id) { r.lock = v; },
                            ObjRef::Item(id) => if let Some(i) = st.doc_mut().item_mut(id) { i.lock = v; },
                        }
                    }
                }
                "hide" | "show" => {
                    let v = if action == "hide" { Some(true) } else { None };
                    for o in &objs {
                        match *o {
                            ObjRef::Road(id) => if let Some(r) = st.doc_mut().road_mut(id) { r.hide = v; },
                            ObjRef::Item(id) => if let Some(i) = st.doc_mut().item_mut(id) { i.hide = v; },
                        }
                    }
                }
                "ground_on" | "ground_off" => {
                    let on = action == "ground_on";
                    for o in &objs {
                        match *o {
                            ObjRef::Road(id) => if let Some(r) = st.doc_mut().road_mut(id) { r.air = if on { None } else { Some(true) }; },
                            ObjRef::Item(id) => if let Some(i) = st.doc_mut().item_mut(id) { i.gnd = if on { Some(true) } else { None }; },
                        }
                    }
                }
                "group" => {
                    let gid = st.doc_mut().nid();
                    let name = args.get("name").and_then(|v| v.as_str()).unwrap_or("Group").to_string();
                    let g = crate::track::DocGroup { id: gid, name };
                    st.doc_mut().groups.get_or_insert_with(Vec::new).push(g);
                    for o in &objs {
                        match *o {
                            ObjRef::Road(id) => if let Some(r) = st.doc_mut().road_mut(id) { r.grp = Some(gid); },
                            ObjRef::Item(id) => if let Some(i) = st.doc_mut().item_mut(id) { i.grp = Some(gid); },
                        }
                    }
                }
                "ungroup" => {
                    for o in &objs {
                        match *o {
                            ObjRef::Road(id) => if let Some(r) = st.doc_mut().road_mut(id) { r.grp = None; },
                            ObjRef::Item(id) => if let Some(i) = st.doc_mut().item_mut(id) { i.grp = None; },
                        }
                    }
                }
                _ => {}
            }
            st.commit();
            st.toast("info", format!("{client}: {action} ({} obj)", result_ids.len()));
            Ok(json!({ "ok": true, "action": action, "ids": result_ids }))
        }

        "track_history" => {
            let action = args.get("action").and_then(|v| v.as_str()).unwrap_or("undo");
            one_of(action, &["undo", "redo"], "action")?;
            let steps = (args.get("steps").and_then(to_num).unwrap_or(1.0).round() as usize).clamp(1, 60);
            let mut done = 0usize;
            for _ in 0..steps {
                let ok = if action == "undo" { st.tabs.undo() } else { st.tabs.redo() };
                if !ok {
                    break;
                }
                done += 1;
            }
            if done > 0 {
                st.mark_dirty_all();
                st.sync_map_text_fields();
            }
            let tab = st.tabs.active_opt();
            Ok(json!({
                "ok": true,
                "action": action,
                "steps": done,
                "undoSteps": tab.map(|t| t.hist.len()).unwrap_or(0),
                "redoSteps": tab.map(|t| t.fut.len()).unwrap_or(0),
                "name": st.doc().name,
                "roads": st.doc().roads.len(),
                "items": st.doc().items.len(),
            }))
        }

        "track_set_view" => {
            if let Some(m) = args.get("mode").and_then(|v| v.as_str()) {
                one_of(m, &["2d", "3d"], "mode")?;
                st.is_3d = m == "3d";
            }
            if let Some(w) = args.get("weather").and_then(|v| v.as_str()) {
                one_of(w, WEATHERS, "weather")?;
                st.doc_mut().weather = w.to_string();
            }
            if let Some(m) = args.get("mood").and_then(|v| v.as_str()) {
                let valid: Vec<&str> = WORLD_MOODS.iter().map(|x| x.id).collect();
                one_of(m, &valid, "mood")?;
                st.doc_mut().mood = m.to_string();
            }
            if let Some(b) = args.get("biome").and_then(|v| v.as_str()) {
                let valid: Vec<&str> = BIOMES.iter().map(|x| x.id).collect();
                one_of(b, &valid, "biome")?;
                st.doc_mut().biome = b.to_string();
                st.scene.land_dirty = true;
            }
            if let Some(g) = args.get("gizmo").and_then(|v| v.as_str()) {
                st.gizmo_mode = GizmoMode::from_str(g).ok_or("gizmo must be all/move/rotate/scale")?;
            }
            if let Some(szv) = args.get("map_size") {
                let sz = clean_size(szv).ok_or("map_size must be { w, h } in meters")?;
                st.doc_mut().size = Some(sz);
                st.scene.lines_dirty = true;
            }
            if args.get("fit").and_then(|v| v.as_bool()) == Some(true) {
                st.fit_view();
            }
            if let Some(x) = args.get("x").and_then(to_num) {
                st.pose.x = x;
                st.pose.ortho = 0.0;
            }
            if let Some(y) = args.get("y").and_then(to_num) {
                st.pose.y = y;
                st.pose.ortho = 0.0;
            }
            if let Some(k) = args.get("zoom").and_then(to_num) {
                st.pose.k = k.clamp(0.08, 12.0);
            }
            if let Some(yaw) = args.get("yaw_deg").and_then(to_num) {
                st.pose.yaw = yaw.to_radians();
            }
            if let Some(pit) = args.get("pitch_deg").and_then(to_num) {
                st.pose.pitch = pit.to_radians().clamp(0.08, 1.54);
            }
            if let Some(sid) = args.get("select_id").and_then(to_num).map(|v| v as u64) {
                if st.doc().item(sid).is_some() {
                    st.select_only(Some(ObjRef::Item(sid)));
                } else if st.doc().road(sid).is_some() {
                    st.select_only(Some(ObjRef::Road(sid)));
                } else {
                    return Err(format!("No object with id {sid}"));
                }
            }
            if args.get("exit_camera").and_then(|v| v.as_bool()) == Some(true) {
                st.exit_camera_view();
            }
            if let Some(cid) = args.get("camera_id").and_then(to_num).map(|v| v as u64) {
                st.jump_to_camera(cid);
            }
            Ok(json!({
                "ok": true,
                "mode": if st.is_3d { "3d" } else { "2d" },
                "mood": st.doc().mood,
                "biome": st.doc().biome,
                "weather": st.doc().weather,
                "gizmo": st.gizmo_mode.as_str(),
                "selectedId": st.selected.first().map(|o| o.id()),
                "activeCameraId": st.active_cam_id,
                "view": { "x": st.pose.x, "y": st.pose.y, "k": st.pose.k },
            }))
        }

        "track_get_ai_brief" => {
            st.sync_scene_for_gpu();
            let md = st.build_blueprint_md();
            let doc = st.doc();
            let cams: Vec<Value> = doc
                .items
                .iter()
                .filter(|i| i.t == "cam_pin")
                .enumerate()
                .map(|(idx, c)| {
                    json!({
                        "id": c.id,
                        "index": idx + 1,
                        "title": c.title.clone().unwrap_or_else(|| format!("Camera {}", idx + 1)),
                        "x": c.x,
                        "y": c.y,
                        "h": c.h.unwrap_or(18.0),
                        "rot": c.rot,
                        "pitch": c.pitch.unwrap_or(28.0),
                        "aiPrompt": c.ai_prompt.clone().unwrap_or_default(),
                    })
                })
                .collect();
            let zones: Vec<Value> = doc
                .items
                .iter()
                .filter(|i| i.t == "zone")
                .map(|z| {
                    json!({
                        "id": z.id,
                        "title": z.title.clone().unwrap_or_else(|| format!("Zone {}", z.id)),
                        "x": z.x,
                        "y": z.y,
                        "size": z.size,
                        "shape": z.shape.clone().unwrap_or_else(|| "circle".into()),
                        "aiPrompt": z.ai_prompt.clone().unwrap_or_default(),
                        "refImage": z.ref_image.clone().unwrap_or_default(),
                    })
                })
                .collect();
            let refs: Vec<Value> = doc
                .items
                .iter()
                .filter(|i| i.ref_image.as_ref().is_some_and(|s| !s.is_empty()))
                .map(|i| {
                    json!({
                        "id": i.id,
                        "t": i.t,
                        "title": i.title.clone().unwrap_or_else(|| i.t.clone()),
                        "refImage": i.ref_image.clone().unwrap_or_default(),
                        "aiPrompt": i.ai_prompt.clone().unwrap_or_default(),
                    })
                })
                .collect();
            let mut out = json!({
                "name": doc.name,
                "mode": doc.mode,
                "mood": doc.mood,
                "biome": doc.biome,
                "weather": doc.weather,
                "blueprintMd": md,
                "cameras": cams,
                "zones": zones,
                "referenceImages": refs,
            });
            if args.get("include_obj").and_then(|v| v.as_bool()) == Some(true) {
                out["greyboxObj"] = json!(buffers_to_obj(
                    st.scene.land_f32_slice(),
                    st.scene.body_f32_slice(),
                    &doc.name
                ));
            }
            Ok(out)
        }

        _ => Err(format!("Unsupported MCP op: {op}")),
    }
}

fn enqueue_mcp_screenshot(st: &mut EditorState, req_id: u64, args: &Value) -> Result<(), String> {
    let clean = args.get("clean").and_then(|v| v.as_bool()).unwrap_or(false);
    let cam_id = args.get("camera_id").and_then(to_num).map(|v| v as u64);
    let (pose, hide_cam) = if let Some(cid) = cam_id {
        let Some(it) = st.doc().item(cid).cloned() else {
            return Err(format!("No cam_pin with id {cid}"));
        };
        if it.t != "cam_pin" {
            return Err(format!("Object {cid} is not a cam_pin"));
        }
        (st.camera_bookmark_pose(&it), Some(cid))
    } else {
        (st.pose, st.active_cam_id)
    };
    let w = (st.viewport_rect[2] as u32).clamp(640, 1920);
    let h = (st.viewport_rect[3] as u32).clamp(400, 1080);
    let (tx, rx) = mpsc::channel();
    st.snapshot_queue.push_back(SnapshotJob {
        pose,
        width: w,
        height: h,
        clean,
        hide_cam_id: hide_cam,
        reply: tx,
    });
    let mcp = Arc::clone(&st.mcp);
    let name = st.doc().name.clone();
    let mode = st.doc().mode.clone();
    let view_mode = if st.is_3d { "3d" } else { "2d" };
    std::thread::spawn(move || match rx.recv() {
        Ok(Ok(png)) => {
            use base64::Engine;
            let b64 = format!(
                "data:image/png;base64,{}",
                base64::engine::general_purpose::STANDARD.encode(&png)
            );
            mcp.complete(
                req_id,
                Ok(json!({
                    "pngBase64": b64,
                    "width": w,
                    "height": h,
                    "viewMode": view_mode,
                    "name": name,
                    "mode": mode,
                    "cameraId": cam_id,
                })),
            );
        }
        Ok(Err(e)) => mcp.complete(req_id, Err(e)),
        Err(_) => mcp.complete(req_id, Err("Screenshot capture dropped".into())),
    });
    st.wake();
    Ok(())
}
