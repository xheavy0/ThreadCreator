---
name: threadtrack
description: >-
  Design, inspect, and edit 2D/3D racing tracks and Twisted Metal-style vehicular
  combat arenas live inside ThreadCreator via MCP.
---

# ThreadCreator Level Design Skill

Use the `threadtrack` MCP tools whenever the user wants to inspect, generate,
or modify a racing track or vehicular combat arena live inside ThreadCreator (formerly ThreadTrack; the MCP server id is still `threadtrack`).

## Core Workflow

1. Call `track_get_ai_brief` (and `track_get_state`) first to read the full structured level-design specification: world mood (`day`/`sunset`/`night`/`neon`/`fog`), biome, weather, district `zone`s, `prompt_pin` instructions, attached `refImage` paths, `cam_pin` shot list, roads/rivers/railways, greybox landmarks, and combat layout.
2. Build or edit using:
   - `track_generate_preset` for fast arena/track foundations (`coliseum`, `rooftop`, `wasteland`, `derby`, `cyberlands`), or `blank` with `map_size: { w, h }` to start from an empty sheet of a chosen size.
   - `track_add_road` for roads (`cond`: `dry`/`wet`/`ice`, `wet`/`ice` patches), ramps, bridges, tunnels, winding rivers (`kind: "river"`), railway tracks (`kind: "rail"`), and the way of a rolling spiked ball (`kind: "ball"`, from Spawner to Ender, with `every` and `speed`).
   - `track_add_objects` for AI blueprint tools (`zone`, `prompt_pin`, `cam_pin`, `scale_ref`, `flow_arrow`), greybox landmarks (`grandstand`, `gate`, `lighttower`, `fueltank`, `container`, `crane`, `helipad`, `garage`, `safezone`, `deathzone`, `blockout`), mountains (`mount`), rocks (`rock`), buildings (`bldg`), bunkers (`bunker`), arenas (`arena`), walls (`wall`), waterfalls (`waterfall`), caves (`cave`), mine shafts (`mineshaft`), trains (`train`), VFX weather zones (`vfx_rain`, `vfx_snow`, `vfx_lightning`, `vfx_storm`, `vfx_tornado`), spawns, weapons, pickups, portals, traps, turn signs (`turnl`, `turnr`: put them near the edge of a road without `rot`, they catch it and face the driver), and secrets — attaching `aiPrompt`, `refImage`, and optional vertical offset `zOff` wherever needed.
   - `track_scatter_traps` to populate roads or combat bowls with randomized hazards.
   - `track_update_objects` to change existing objects by ID (move, resize, rotate, retitle) instead of removing and re-adding them; read IDs with `track_get_doc`.
   - `track_edit_road` for the points of existing roads (merge, cut, cut lengthwise, straighten, lay an end on an edge, round, move) and `track_arrange_objects` to duplicate, move, group, parent, lock or hide by ID.
   - `track_history` to undo or redo a step. Check `warnings` and `skipped` in every reply: they name the fields or types that were refused.
   - When `track_get_state` returns a `mapSize`, keep the content inside it: the boundary is centered on (0, 0), so X runs from `-w/2` to `w/2` and Y from `-h/2` to `h/2`. `outsideMap` lists the IDs that cross it.
3. Call `track_set_view` (supporting `mode`, `mood`, `biome`, `weather`, `map_size`, `gizmo`, `select_id`, camera angles) and `track_screenshot` (optionally passing `camera_id` for each `cam_pin`) to visually inspect the blueprint from multiple angles.

## Twisted Metal Arena Design Checklist

- Place at least 4–8 well-spaced `spawn` pads facing inward toward action hubs.
- Balance `weapon`, `heal`, and `shield` stations across risk/reward zones (high ground vs pit hazards).
- Mix verticality: elevated `arena` decks, `jpad` launchers, `kick` ramps, and paired `portal` gates (`pair: "A"`, `"B"`).
- Hide at least 1–2 `easter` relics behind a destructible `secretwall` or wired to a `switch` (`tag` / `targetTag`).
- Frame the horizon with `mount` peaks, `bldg` towers (mark key landmarks `destructible: true`), and `bunker` cover.
