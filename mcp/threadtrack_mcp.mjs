#!/usr/bin/env node
// ThreadCreator MCP Server (stdio, zero dependencies). The server id stays "threadtrack", the app's
// former name, so clients that are already connected keep working.
// Connects Claude Code, Codex, and Antigravity directly to a running ThreadCreator desktop app
// over 127.0.0.1:37210 using the auth token stored in ~/.threadtrack/bridge.json.

import fs from 'node:fs';
import net from 'node:net';
import os from 'node:os';
import path from 'node:path';
import crypto from 'node:crypto';
import readline from 'node:readline';

const SERVER_NAME = 'threadtrack';
const SERVER_VERSION = '0.3.1';
const SESSION_ID = crypto.randomBytes(8).toString('hex');
const BRIDGE_CFG = path.join(os.homedir(), '.threadtrack', 'bridge.json');

let clientName = 'unknown';

function readBridgeConfig() {
  try {
    const raw = fs.readFileSync(BRIDGE_CFG, 'utf8');
    const cfg = JSON.parse(raw);
    if (!cfg || !cfg.token) return null;
    return cfg;
  } catch {
    return null;
  }
}

function callBridge(op, args = {}, timeoutMs = 45000) {
  return new Promise((resolve, reject) => {
    const cfg = readBridgeConfig();
    if (!cfg) {
      reject(
        new Error(
          `ThreadCreator bridge config not found at ${BRIDGE_CFG}. Launch the ThreadCreator desktop app first.`
        )
      );
      return;
    }

    const sock = net.connect({ host: '127.0.0.1', port: cfg.port || 37210 });
    let buf = '';
    const timer = setTimeout(() => {
      sock.destroy();
      reject(new Error('ThreadCreator did not respond in time.'));
    }, timeoutMs);

    sock.setEncoding('utf8');
    sock.on('connect', () => {
      const payload = {
        token: cfg.token,
        session: SESSION_ID,
        client: clientName,
        cwd: process.cwd(),
        op,
        args,
      };
      sock.write(JSON.stringify(payload) + '\n');
    });

    sock.on('data', (chunk) => {
      buf += chunk;
      const nl = buf.indexOf('\n');
      if (nl < 0) return;
      clearTimeout(timer);
      sock.end();
      try {
        const res = JSON.parse(buf.slice(0, nl));
        if (res.ok) resolve(res.result);
        else reject(new Error(res.error || 'ThreadCreator rejected the request.'));
      } catch (err) {
        reject(new Error('Invalid JSON reply from ThreadCreator: ' + err.message));
      }
    });

    sock.on('error', (err) => {
      clearTimeout(timer);
      if (err.code === 'ECONNREFUSED') {
        reject(new Error('ThreadCreator is not running. Open the ThreadCreator desktop app and retry.'));
      } else {
        reject(err);
      }
    });
  });
}

const ITEM_TYPE = { type: 'string', description: 'Item type key (e.g. mount, bldg, arena, spawn, sprace / sparena / spworld / spchal for the spawns of a race, a battle arena, the open world and a challenge, weapon, heal, rtrap, easter, secretwall, switch, portal, jpad).' };
const ITEM_FIELDS = {
  x: { type: 'number' },
  y: { type: 'number' },
  size: { type: 'number', description: 'Diameter or primary size in meters.' },
  w: { type: 'number', description: 'Width in meters (buildings, walls, arenas, kickers).' },
  d: { type: 'number', description: 'Depth/length in meters (buildings, bunkers, arenas).' },
  h: { type: 'number', description: 'Height in meters (mountains, buildings, walls, jump pads, hazards).' },
  zOff: { type: 'number', description: 'Optional vertical elevation offset in meters above ground/arena surface (e.g. for floating/elevated landmarks).' },
  rot: { type: 'number', description: 'Rotation in degrees.' },
  free: { type: 'boolean', description: 'Traps and prizes only. Left out or false: the object is attached to the road it stands on and never leaves it. true: it is not attached, goes anywhere and keeps its height.' },
  destructible: { type: 'boolean', description: 'Whether a building/bunker/wall can be destroyed in combat.' },
  shape: { type: 'string', enum: ['oct', 'circle', 'rect', 'box', 'cyl', 'ramp', 'cone', 'dome', 'cap'], description: 'arena: oct/circle/rect. zone: circle/rect. blockout: box/cyl/ramp/cone/dome/cap (cap: cylinder with a dome on top).' },
  form: { type: 'string', enum: ['boulder', 'slab', 'spire', 'pile', 'pillars', 'arch', 'pebbles'], description: 'rock: its form.' },
  tone: { type: 'string', enum: ['grey', 'sand', 'dark', 'red', 'moss'], description: 'rock: its color.' },
  wallH: { type: 'number', description: 'Arena perimeter wall height in meters.' },
  mat: { type: 'string', description: 'Surface/material (concrete, asphalt, metal, sand, earth, acid, lava, electric).' },
  weapon: { type: 'string', description: 'Weapon subtype (missile, homing, napalm, mg, freeze, ricochet, lightning).' },
  pair: { type: 'string', description: 'Portal pair letter (A, B, C, D).' },
  tag: { type: 'string', description: 'Event tag for linking switches to traps/secret walls/Easter eggs.' },
  targetTag: { type: 'string', description: 'Target tag fired by a switch or boss trigger.' },
  title: { type: 'string', description: 'Title for Easter eggs, boss events, or landmarks.' },
  hint: { type: 'string', description: 'Discovery hint for an Easter egg.' },
  reward: { type: 'string', description: 'Reward text for an Easter egg.' },
  hidden: { type: 'boolean', description: 'Mark an Easter egg as hidden secret.' },
  cars: { type: 'number', description: 'Number of train cars/wagons (1 to 6, for train).' },
  speed: { type: 'number', description: 'Train animation speed along nearby rail (0 = static).' },
  aiPrompt: { type: 'string', description: 'Detailed AI builder instruction/prompt attached to any object, zone, or prompt_pin.' },
  refImage: { type: 'string', description: 'Local reference image path attached to any object or prompt_pin.' },
  priority: { type: 'string', enum: ['hero', 'gameplay', 'detail'], description: 'Priority tier for prompt_pin.' },
  refKind: { type: 'string', enum: ['car', 'truck', 'human'], description: 'Scale silhouette subtype for scale_ref.' },
  flowKind: { type: 'string', enum: ['route', 'flank', 'sightline', 'ambush'], description: 'Arrow subtype for flow_arrow.' },
  color: { type: 'string', description: 'Hex accent color for zone or custom blockout.' },
  pitch: { type: 'number', description: 'Camera pitch angle in degrees for cam_pin (10 to 85).' },
  flat: { type: 'boolean', description: 'cam_pin only: true for a view without perspective (isometric or a plan).' },
  text: { type: 'string', description: 'Text content for note items.' },
};

const TOOLS = [
  {
    name: 'track_get_state',
    description:
      'Inspect the current open map in ThreadCreator: name, map mode (racing/arena/hybrid), road count, arena/combat readiness stats, counts of mountains, buildings, traps, spawns, pickups, and Easter eggs, plus world bounds. mapSize is the map boundary { w, h } in meters centered on (0, 0), or null when the map has none; outsideMap lists the IDs of objects and roads that cross it. openProjects lists the maps open in tabs; every tool works on the active one.',
    inputSchema: { type: 'object', properties: {} },
  },
  {
    name: 'track_get_doc',
    description:
      'Return the full JSON document of the currently open map in ThreadCreator (roads, features, items, mode, name, laps). Roads and items may carry grp (ID of a group in groups), par (ID of the parent they move with) and hide: true (not drawn, still part of the map).',
    inputSchema: { type: 'object', properties: {} },
  },
  {
    name: 'track_set_doc',
    description:
      'Replace the entire active map in ThreadCreator with a validated JSON track/arena document (pushed live into the 2D/3D viewport with full Undo support).',
    inputSchema: {
      type: 'object',
      properties: {
        doc: {
          type: 'object',
          description: 'Complete ThreadCreator JSON document with name, mode, laps, next, roads, items, and optionally size { w, h } (map boundary in meters, centered on 0, 0).',
        },
        fit_view: { type: 'boolean', description: 'Fit camera to the new map (default true).' },
      },
      required: ['doc'],
    },
  },
  {
    name: 'track_generate_preset',
    description:
      'Generate a complete playable level preset live in ThreadCreator: "coliseum" (Twisted Metal walled combat bowl), "rooftop" (skyline rooftop battle with portals & jump pads), "wasteland" (canyon demolition arena with mountains, bunkers, random traps & secrets), "derby" (figure-8 destruction derby), "cyberlands" (default racing circuit), or "blank" (an empty sheet; pass map_size to give it a boundary).',
    inputSchema: {
      type: 'object',
      properties: {
        preset: {
          type: 'string',
          enum: ['coliseum', 'rooftop', 'wasteland', 'derby', 'cyberlands', 'blank'],
          description: 'Preset template ID to generate.',
        },
        name: { type: 'string', description: 'Optional custom map name.' },
        map_size: {
          type: 'object',
          properties: { w: { type: 'number', description: 'Width along X in meters.' }, h: { type: 'number', description: 'Length along Y in meters.' } },
          required: ['w', 'h'],
          description: 'Optional map boundary, centered on (0, 0). Each side is 40 to 4000 m.',
        },
      },
      required: ['preset'],
    },
  },
  {
    name: 'track_add_road',
    description:
      'Add a new road, ramp, elevated highway, ring, or filled field/plaza to the live ThreadCreator map.',
    inputSchema: {
      type: 'object',
      properties: {
        name: { type: 'string', description: 'Road name.' },
        kind: {
          type: 'string',
          enum: ['earth', 'wood', 'stone', 'asphalt', 'metal', 'sand', 'field', 'river', 'rail', 'ball'],
          description: 'Road/spline surface material (including river waterway and railway tracks). ball: the way of a rolling spiked ball, from its Spawner (first point) to its Ender (last point); width and height are set by the editor.',
        },
        every: { type: 'number', description: 'For kind ball: a new ball every so many seconds (default 3).' },
        speed: { type: 'number', description: 'For kind ball: speed of the ball in km/h (default 50).' },
        cond: {
          type: 'string',
          enum: ['dry', 'wet', 'ice'],
          description: 'Road weather condition (dry, wet, or frozen ice).',
        },
        liq: { type: 'string', enum: ['water', 'lava', 'acid', 'poison', 'oil', 'mud', 'swamp', 'custom'], description: 'For kind river: the liquid. A river with closed and fill true is a pool; its pts are the shore (use width 4).' },
        lc: { type: 'string', description: 'Hex color of a custom liquid.' },
        low: { type: 'number', description: 'For kind river: how far the surface is below the edge, in meters (default 1.2).' },
        deep: { type: 'number', description: 'For kind river: depth in meters.' },
        dmg: { type: 'number', description: 'For kind river: damage per second to vehicles in it. Default: lava 40, acid 25, poison 15, swamp 5, others 0.' },
        rim: { type: 'boolean', description: 'Stones along the shore of a pool.' },
        closed: { type: 'boolean', description: 'Whether the road closes into a loop.' },
        fill: { type: 'boolean', description: 'Fill interior of a closed loop as an arena/plaza.' },
        pts: {
          type: 'array',
          description: 'Control points as [x, y, z, width] arrays (minimum 2 points).',
          items: { type: 'array', items: { type: 'number' }, minItems: 4, maxItems: 4 },
        },
        feats: {
          type: 'array',
          description: 'Optional road features (up, down, gap, drop, dip, hump, tl, tr, verge, brw, brl, brs, tun, block, wet, ice, fence, wfall). fence: sd both/left/right, on road/verge, thru true closes junctions too. wfall: a step in a river, h meters high.',
          items: { type: 'object' },
        },
      },
      required: ['pts'],
    },
  },
  {
    name: 'track_add_objects',
    description:
      'Batch-place AI blueprint pins, greybox landmarks, world/water/VFX/underground/railway elements, combat props, traps, pickups, or Easter eggs. Supported types: zone, prompt_pin, cam_pin, scale_ref, flow_arrow, grandstand, gate, lighttower, fueltank, container, crane, helipad, garage, safezone, deathzone, blockout, mount, rock, bldg, bunker, wall, arena, pine, waterfall, cave, mineshaft, train, vfx_rain, vfx_snow, vfx_lightning, vfx_storm, vfx_tornado, spawn, boss, weapon, heal, shield, portal, jpad, rtrap, mine, flame, crusher, hazard, saw, laser, thorns, cata, kick, easter, secretwall, switch, blue, orange, box, turbo, start, finish, turnl, turnr (turn signs: within 10 m of the edge of a road they catch it and face the driver; leave rot out for that), ghump, gdip, note.',
    inputSchema: {
      type: 'object',
      properties: {
        items: {
          type: 'array',
          description: 'Array of item specs to add.',
          items: {
            type: 'object',
            properties: { t: ITEM_TYPE, ...ITEM_FIELDS },
            required: ['t', 'x', 'y'],
          },
        },
      },
      required: ['items'],
    },
  },
  {
    name: 'track_update_objects',
    description:
      'Edit existing objects in place by ID: move them (x, y), resize, rotate, retitle, or change any other field that track_add_objects accepts. Fields you leave out keep their value. An object that stands on a road stays on it: traps and prizes always, unless free is true; others come loose more than 6 m past its edge. Read IDs with track_get_doc.',
    inputSchema: {
      type: 'object',
      properties: {
        items: {
          type: 'array',
          description: 'Objects to change, each with its id and only the fields to change.',
          items: {
            type: 'object',
            properties: { id: { type: 'number', description: 'ID of the existing object.' }, ...ITEM_FIELDS },
            required: ['id'],
          },
        },
      },
      required: ['items'],
    },
  },
  {
    name: 'track_edit_road',
    description:
      'Work on the points of existing roads. merge: chosen points become one (road ends are joined, one end alone goes onto the edge of a road within 7 m), merge_last: at the last point given, unmerge, cut: the road is cut at the points, cut_lengthwise: between two middle points the road becomes two halves side by side, straighten: the stretch between two middle points becomes straight, to_edge: the end goes onto the edge beside it, sharp, round (radius), delete_points, move (dx, dy, dz; neighbours follow softly). ok false means nothing changed, message says why. Point indexes can change after every call: read the document again.',
    inputSchema: {
      type: 'object',
      properties: {
        action: { type: 'string', enum: ['merge', 'merge_last', 'unmerge', 'cut', 'cut_lengthwise', 'straighten', 'to_edge', 'sharp', 'round', 'delete_points', 'move'] },
        points: {
          type: 'array',
          description: 'The points: road ID, index in pts (from 0) and which part of it.',
          items: { type: 'object', properties: { road: { type: 'number' }, i: { type: 'number' }, side: { type: 'string', enum: ['middle', 'left', 'right'], description: 'Default middle.' } }, required: ['road', 'i'] },
        },
        dx: { type: 'number' }, dy: { type: 'number' }, dz: { type: 'number' },
        radius: { type: 'number', description: 'For round: radius in meters (3 to 200).' },
      },
      required: ['action', 'points'],
    },
  },
  {
    name: 'track_arrange_objects',
    description:
      'Duplicate, move, group, parent, lock, hide roads and objects by ID. duplicate and move take dx, dy, dz (meters) and rotate (degrees); children come along. ground_on: the ground comes up with a lifted object, ground_off: it hangs in the air.',
    inputSchema: {
      type: 'object',
      properties: {
        action: { type: 'string', enum: ['duplicate', 'move', 'group', 'ungroup', 'parent', 'unparent', 'lock', 'unlock', 'hide', 'show', 'ground_on', 'ground_off'] },
        ids: { type: 'array', items: { type: 'number' }, description: 'IDs of roads and objects.' },
        dx: { type: 'number' }, dy: { type: 'number' }, dz: { type: 'number' }, rotate: { type: 'number' },
        parent_id: { type: 'number', description: 'For parent: what they hang on.' },
        name: { type: 'string', description: 'For group: its name.' },
      },
      required: ['action', 'ids'],
    },
  },
  {
    name: 'track_history',
    description: 'Undo or redo edits in the live map, including edits made by the user. Use it to take back your own last change.',
    inputSchema: {
      type: 'object',
      properties: {
        action: { type: 'string', enum: ['undo', 'redo'], description: 'Default undo.' },
        steps: { type: 'number', description: 'Number of steps (1 to 60, default 1).' },
      },
    },
  },
  {
    name: 'track_scatter_traps',
    description:
      'Randomly scatter combat traps across the active map (on roads, arenas, or within a specified radius around a center point).',
    inputSchema: {
      type: 'object',
      properties: {
        count: { type: 'number', description: 'Number of traps to place (1 to 60, default 12).' },
        pool: {
          type: 'array',
          items: { type: 'string' },
          description: 'Allowed trap types (default ["rtrap","mine","flame","saw","thorns","laser","crusher","hazard"]).',
        },
        center_x: { type: 'number', description: 'Optional center X for radial scatter.' },
        center_y: { type: 'number', description: 'Optional center Y for radial scatter.' },
        radius: { type: 'number', description: 'Optional scatter radius in meters (if omitted, scatters across existing roads & arenas).' },
        min_spacing: { type: 'number', description: 'Minimum meters between placed traps (default 18).' },
      },
    },
  },
  {
    name: 'track_remove_objects',
    description: 'Remove items or roads by ID or by item type from the live map. Objects attached to a removed road are removed with it.',
    inputSchema: {
      type: 'object',
      properties: {
        item_ids: { type: 'array', items: { type: 'number' }, description: 'Specific item IDs to remove.' },
        road_ids: { type: 'array', items: { type: 'number' }, description: 'Specific road IDs to remove.' },
        item_types: { type: 'array', items: { type: 'string' }, description: 'Remove all items matching these type keys.' },
      },
    },
  },
  {
    name: 'track_set_view',
    description: 'Control the ThreadCreator viewport camera: switch 2D/3D, fit the map, focus on (x, y), or adjust 3D yaw/pitch/zoom.',
    inputSchema: {
      type: 'object',
      properties: {
        mode: { type: 'string', enum: ['2d', '3d'], description: 'Switch viewport mode.' },
        fit: { type: 'boolean', description: 'Fit the entire map in view.' },
        x: { type: 'number', description: 'World X target to center on.' },
        y: { type: 'number', description: 'World Y target to center on.' },
        zoom: { type: 'number', description: 'Zoom scale (0.1 to 10).' },
        yaw_deg: { type: 'number', description: '3D camera azimuth angle in degrees.' },
        pitch_deg: { type: 'number', description: '3D camera elevation tilt in degrees (5 to 88).' },
        weather: { type: 'string', enum: ['clear', 'rain', 'snow', 'lightning', 'storm'], description: 'Optional global scene weather atmosphere.' },
        mood: { type: 'string', enum: ['day', 'sunset', 'night', 'neon', 'fog'], description: 'Optional world lighting / time-of-day mood.' },
        biome: { type: 'string', enum: ['temperate', 'desert', 'arctic', 'urban', 'volcanic'], description: 'Optional ground biome color palette.' },
        map_size: {
          type: 'object',
          properties: { w: { type: 'number', description: 'Width along X in meters.' }, h: { type: 'number', description: 'Length along Y in meters.' } },
          required: ['w', 'h'],
          description: 'Optional: set or change the map boundary, centered on (0, 0). Each side is 40 to 4000 m.',
        },
        gizmo: { type: 'string', enum: ['all', 'move', 'rotate', 'scale'], description: 'Switch 3D/2D transform gizmo mode.' },
        select_id: { type: 'number', description: 'Optional item ID to select in the viewport (displays its 3D transform gizmo & Inspector).' },
        camera_id: { type: 'number', description: 'Optional cam_pin ID to look directly through its 3D lens.' },
        exit_camera: { type: 'boolean', description: 'Return from active camera view back to free orbit view.' },
      },
    },
  },
  {
    name: 'track_get_ai_brief',
    description:
      'Generate and return the complete structured Markdown level-design blueprint (BLUEPRINT.md), camera bookmark list, zone prompts, reference image paths, and optional 3D Greybox OBJ summary so an AI agent can accurately reconstruct the full 3D environment in Unreal, Unity, Godot, Blender, or Three.js.',
    inputSchema: {
      type: 'object',
      properties: {
        include_obj: { type: 'boolean', description: 'Also return raw Wavefront .obj greybox geometry text (default false; can be large).' },
      },
    },
  },
  {
    name: 'track_screenshot',
    description:
      'Capture a live PNG screenshot of the ThreadCreator 2D/3D viewport — optionally from a specific Camera Bookmark (camera_id) — so you can visually inspect the blueprint from multiple angles.',
    inputSchema: {
      type: 'object',
      properties: {
        clean: { type: 'boolean', description: 'Hide selection overlays/control points for a clean shot (default false).' },
        camera_id: { type: 'number', description: 'Optional cam_pin item ID to temporarily jump to and capture.' },
      },
    },
  },
];

async function runTool(name, args) {
  const result = await callBridge(name, args || {});
  if (name === 'track_screenshot' && result && typeof result.pngBase64 === 'string') {
    const raw = result.pngBase64.replace(/^data:image\/png;base64,/, '');
    const meta = { ...result };
    delete meta.pngBase64;
    return {
      content: [
        { type: 'image', data: raw, mimeType: 'image/png' },
        { type: 'text', text: JSON.stringify(meta, null, 2) },
      ],
    };
  }
  return {
    content: [{ type: 'text', text: JSON.stringify(result, null, 2) }],
  };
}

function send(msg) {
  process.stdout.write(JSON.stringify(msg) + '\n');
}

const rl = readline.createInterface({ input: process.stdin, crlfDelay: Infinity });
rl.on('line', async (line) => {
  const trimmed = line.trim();
  if (!trimmed) return;
  let req;
  try {
    req = JSON.parse(trimmed);
  } catch {
    return;
  }

  const { id, method, params } = req;
  if (method === 'notifications/initialized' || method === 'notifications/cancelled') {
    return;
  }

  try {
    if (method === 'initialize') {
      clientName = params?.clientInfo?.name || 'mcp-client';
      // Ping bridge quietly so ThreadCreator registers the session if open
      callBridge('hello', {}, 2500).catch(() => {});
      send({
        jsonrpc: '2.0',
        id,
        result: {
          protocolVersion: params?.protocolVersion || '2024-11-05',
          capabilities: { tools: {} },
          serverInfo: { name: SERVER_NAME, version: SERVER_VERSION },
        },
      });
      return;
    }

    if (method === 'ping') {
      send({ jsonrpc: '2.0', id, result: {} });
      return;
    }

    if (method === 'tools/list') {
      send({ jsonrpc: '2.0', id, result: { tools: TOOLS } });
      return;
    }

    if (method === 'tools/call') {
      const toolName = params?.name;
      const toolArgs = params?.arguments || {};
      try {
        const res = await runTool(toolName, toolArgs);
        send({ jsonrpc: '2.0', id, result: res });
      } catch (err) {
        send({
          jsonrpc: '2.0',
          id,
          result: {
            isError: true,
            content: [{ type: 'text', text: String(err?.message || err) }],
          },
        });
      }
      return;
    }

    if (id !== undefined) {
      send({
        jsonrpc: '2.0',
        id,
        error: { code: -32601, message: `Method not found: ${method}` },
      });
    }
  } catch (err) {
    if (id !== undefined) {
      send({
        jsonrpc: '2.0',
        id,
        error: { code: -32603, message: String(err?.message || err) },
      });
    }
  }
});
