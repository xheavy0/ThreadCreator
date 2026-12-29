// Playable Twisted Metal Arena & Racing Preset Generators for ThreadTrack.

const TAU = Math.PI * 2;

function ringPts(cx, cy, r, z, w, count = 36) {
  return Array.from({ length: count }, (_, i) => {
    const a = (i / count) * TAU;
    return [
      Math.round((cx + Math.cos(a) * r) * 10) / 10,
      Math.round((cy + Math.sin(a) * r) * 10) / 10,
      z,
      w,
    ];
  });
}

function linePts(x0, y0, z0, x1, y1, z1, w, steps = 10) {
  return Array.from({ length: steps + 1 }, (_, i) => {
    const t = i / steps;
    return [
      Math.round((x0 + (x1 - x0) * t) * 10) / 10,
      Math.round((y0 + (y1 - y0) * t) * 10) / 10,
      Math.round((z0 + (z1 - z0) * t) * 10) / 10,
      w,
    ];
  });
}

export function buildPreset(presetId, lang = 'ka', customName = '') {
  const ka = lang === 'ka';
  let id = 1;
  const nid = () => id++;

  if (presetId === 'coliseum') {
    const items = [];
    // Main octagonal combat bowl
    items.push({ id: nid(), t: 'arena', x: 0, y: 0, size: 220, shape: 'oct', wallH: 14, mat: 'concrete', rot: 0, h: 0 });
    // Central hazard pit + overhead crusher
    items.push({ id: nid(), t: 'hazard', x: 0, y: 0, size: 34, mat: 'lava', h: 1.5, rot: 0, tag: 'pit-trap' });
    items.push({ id: nid(), t: 'crusher', x: 0, y: 0, size: 22, h: 16, rot: 0, tag: 'pit-trap' });

    // 8 Vehicle spawn points facing center
    for (let i = 0; i < 8; i++) {
      const a = (i / 8) * TAU + Math.PI / 8;
      const dist = 78;
      items.push({
        id: nid(),
        t: 'spawn',
        x: Math.round(Math.cos(a) * dist),
        y: Math.round(Math.sin(a) * dist),
        size: 10,
        rot: Math.round((((a + Math.PI) * 180) / Math.PI) % 360),
      });
    }

    // Weapons, Health, Shields
    const weapons = ['missile', 'homing', 'napalm', 'freeze'];
    for (let i = 0; i < 4; i++) {
      const a = (i / 4) * TAU;
      items.push({ id: nid(), t: 'weapon', x: Math.round(Math.cos(a) * 52), y: Math.round(Math.sin(a) * 52), size: 6, rot: 0, weapon: weapons[i] });
    }
    items.push({ id: nid(), t: 'heal', x: 0, y: 128, size: 9, rot: 0 });
    items.push({ id: nid(), t: 'heal', x: 0, y: -128, size: 9, rot: 0 });
    items.push({ id: nid(), t: 'shield', x: 128, y: 0, size: 8, rot: 0 });
    items.push({ id: nid(), t: 'shield', x: -128, y: 0, size: 8, rot: 0 });

    // Paired Stargate Portals (pit <-> upper rim)
    items.push({ id: nid(), t: 'portal', x: -45, y: 45, size: 10, rot: 45, pair: 'A' });
    items.push({ id: nid(), t: 'portal', x: 128, y: 85, size: 10, rot: 225, pair: 'A' });
    items.push({ id: nid(), t: 'portal', x: 45, y: -45, size: 10, rot: 225, pair: 'B' });
    items.push({ id: nid(), t: 'portal', x: -128, y: -85, size: 10, rot: 45, pair: 'B' });

    // Launch jump pads & kickers
    items.push({ id: nid(), t: 'jpad', x: 35, y: 35, size: 10, h: 18, rot: 45 });
    items.push({ id: nid(), t: 'jpad', x: -35, y: -35, size: 10, h: 18, rot: 225 });

    // Tactical cover bunkers & destructible stadium towers
    for (const [bx, by, rot] of [[-58, 0, 0], [58, 0, 0], [0, -58, 90], [0, 58, 90]]) {
      items.push({ id: nid(), t: 'bunker', x: bx, y: by, w: 18, d: 10, h: 7, rot, destructible: true });
    }
    for (const [tx, ty] of [[-170, -145], [170, -145], [170, 145], [-170, 145]]) {
      items.push({ id: nid(), t: 'bldg', x: tx, y: ty, w: 34, d: 34, h: 52, rot: 45, destructible: true });
    }

    // Traps & Random Trap Spawners
    items.push({ id: nid(), t: 'rtrap', x: 42, y: 12, size: 12, rot: 0 });
    items.push({ id: nid(), t: 'rtrap', x: -42, y: -12, size: 12, rot: 0 });
    items.push({ id: nid(), t: 'flame', x: 26, y: -26, size: 9, rot: 0 });
    items.push({ id: nid(), t: 'flame', x: -26, y: 26, size: 9, rot: 0 });
    items.push({ id: nid(), t: 'mine', x: 64, y: 64, size: 6, rot: 0 });
    items.push({ id: nid(), t: 'mine', x: -64, y: -64, size: 6, rot: 0 });

    // Hidden Easter Egg behind a destructible cracked secret wall + linked switch
    items.push({ id: nid(), t: 'secretwall', x: -96, y: -62, w: 22, h: 12, rot: -35, destructible: true, tag: 'vault-door' });
    items.push({
      id: nid(),
      t: 'easter',
      x: -112,
      y: -74,
      size: 6,
      rot: 0,
      hidden: true,
      tag: 'vault-door',
      title: ka ? 'კოლიზეუმის საიდუმლო გვირგვინი' : 'Coliseum Secret Crown',
      hint: ka ? 'ააფეთქე გაბზარული კედელი სამხრეთ-დასავლეთით' : 'Blast the cracked SW wall to enter the secret alcove',
      reward: ka ? 'საიდუმლო ბოსის მანქანა' : 'Unlocks Secret Boss Vehicle',
    });
    items.push({ id: nid(), t: 'switch', x: 0, y: 92, size: 7, rot: 0, targetTag: 'pit-trap' });

    // Scenic dramatic mountain ring outside the coliseum
    for (const [mx, my, sz, mh] of [
      [-260, 210, 140, 95],
      [250, 220, 150, 105],
      [270, -200, 135, 88],
      [-255, -210, 145, 92],
      [0, 285, 130, 82],
    ]) {
      items.push({ id: nid(), t: 'mount', x: mx, y: my, size: sz, h: mh, rot: 0 });
    }

    // Elevated spectator perimeter highway + 4 entry ramps
    const roads = [
      {
        id: nid(),
        name: ka ? 'ზედა საბრძოლო რგოლი' : 'Upper Combat Ring',
        kind: 'asphalt',
        closed: true,
        pts: ringPts(0, 0, 142, 16, 24, 36),
        feats: [],
      },
      {
        id: nid(),
        name: ka ? 'ჩრდილოეთის პანდუსი' : 'North Entry Ramp',
        kind: 'metal',
        closed: false,
        pts: linePts(0, 74, 0, 0, 138, 16, 18, 6),
        feats: [],
      },
      {
        id: nid(),
        name: ka ? 'სამხრეთის პანდუსი' : 'South Entry Ramp',
        kind: 'metal',
        closed: false,
        pts: linePts(0, -74, 0, 0, -138, 16, 18, 6),
        feats: [],
      },
    ];

    return {
      name: customName || (ka ? 'საბრძოლო კოლიზეუმი (არენა)' : 'Battle Coliseum Arena'),
      mode: 'arena',
      laps: 1,
      next: id + 5,
      roads,
      items,
    };
  }

  if (presetId === 'rooftop') {
    const items = [];
    // 4 High-rise rooftop combat platforms
    items.push({ id: nid(), t: 'arena', x: -95, y: 0, size: 120, w: 125, d: 115, shape: 'rect', wallH: 6, mat: 'asphalt', h: 24, rot: 0 });
    items.push({ id: nid(), t: 'arena', x: 95, y: 0, size: 120, w: 125, d: 115, shape: 'rect', wallH: 6, mat: 'asphalt', h: 24, rot: 0 });
    items.push({ id: nid(), t: 'arena', x: 0, y: 125, size: 105, w: 130, d: 90, shape: 'rect', wallH: 5, mat: 'metal', h: 32, rot: 0 });
    items.push({ id: nid(), t: 'arena', x: 0, y: -120, size: 100, w: 115, d: 88, shape: 'rect', wallH: 5, mat: 'concrete', h: 20, rot: 0 });

    // Skyscrapers & rooftop structures
    for (const [bx, by, bw, bd, bh] of [
      [-185, 90, 44, 44, 88],
      [185, 90, 46, 42, 95],
      [-185, -95, 42, 46, 76],
      [185, -95, 48, 44, 82],
      [-95, 25, 24, 24, 42],
      [95, -25, 24, 24, 42],
    ]) {
      items.push({ id: nid(), t: 'bldg', x: bx, y: by, w: bw, d: bd, h: bh, rot: 0, destructible: true });
    }

    // Spawns
    for (const [sx, sy, rot] of [
      [-130, -35, 25], [-130, 35, -25], [130, -35, 155], [130, 35, -155], [0, 150, -90], [0, -145, 90],
    ]) {
      items.push({ id: nid(), t: 'spawn', x: sx, y: sy, size: 10, rot });
    }

    // Jump pads, portals, pickups, traps
    items.push({ id: nid(), t: 'jpad', x: -45, y: 0, size: 11, h: 22, rot: 0 });
    items.push({ id: nid(), t: 'jpad', x: 45, y: 0, size: 11, h: 22, rot: 180 });
    items.push({ id: nid(), t: 'portal', x: -95, y: -38, size: 10, rot: 0, pair: 'A' });
    items.push({ id: nid(), t: 'portal', x: 0, y: 125, size: 10, rot: 180, pair: 'A' });
    items.push({ id: nid(), t: 'weapon', x: 0, y: 115, size: 6, rot: 0, weapon: 'homing' });
    items.push({ id: nid(), t: 'weapon', x: 0, y: -115, size: 6, rot: 0, weapon: 'lightning' });
    items.push({ id: nid(), t: 'heal', x: -95, y: 0, size: 9, rot: 0 });
    items.push({ id: nid(), t: 'shield', x: 95, y: 0, size: 9, rot: 0 });
    items.push({ id: nid(), t: 'rtrap', x: -75, y: 20, size: 12, rot: 0 });
    items.push({ id: nid(), t: 'rtrap', x: 75, y: -20, size: 12, rot: 0 });
    items.push({ id: nid(), t: 'laser', x: 0, y: 0, size: 16, rot: 0 });
    items.push({ id: nid(), t: 'flame', x: 25, y: 125, size: 9, rot: 0 });
    items.push({ id: nid(), t: 'mine', x: -25, y: -120, size: 6, rot: 0 });
    items.push({ id: nid(), t: 'boss', x: 0, y: 145, size: 16, rot: 0, title: ka ? 'სახურავის ვერტმფრენი ბოსი' : 'Rooftop Gunship Boss' });

    // Rooftop Easter Egg
    items.push({
      id: nid(),
      t: 'easter',
      x: 185,
      y: 90,
      size: 6,
      rot: 0,
      hidden: true,
      title: ka ? 'ცათამბჯენის ოქროს ანტენა' : 'Skyscraper Golden Spire',
      hint: ka ? 'გადახტი ჩრდილო-აღმოსავლეთის სახურავზე ჯამპ-პადით' : 'Launch onto the NE skyscraper roof using jump pads',
      reward: ka ? 'უსასრულო ტურბო' : 'Infinite Turbo Easter Egg',
    });

    const roads = [
      {
        id: nid(),
        name: ka ? 'ცენტრალური ფოლადის ხიდი' : 'Central Skybridge',
        kind: 'metal',
        closed: false,
        pts: linePts(-42, 0, 24, 42, 0, 24, 18, 6),
        feats: [{ id: nid(), t: 'brs', a: 5, b: 78, h: 0 }],
      },
      {
        id: nid(),
        name: ka ? 'ჩრდილოეთის ესტაკადა' : 'North Ramp Bridge',
        kind: 'metal',
        closed: false,
        pts: linePts(-65, 48, 24, -22, 92, 32, 16, 6),
        feats: [],
      },
      {
        id: nid(),
        name: ka ? 'სამხრეთის ესტაკადა' : 'South Ramp Bridge',
        kind: 'metal',
        closed: false,
        pts: linePts(65, -48, 24, 22, -88, 20, 16, 6),
        feats: [],
      },
    ];

    return {
      name: customName || (ka ? 'სახურავების ბრძოლა' : 'Skyline Rooftop Havoc'),
      mode: 'arena',
      laps: 1,
      next: id + 5,
      roads,
      items,
    };
  }

  if (presetId === 'wasteland') {
    const items = [];
    items.push({ id: nid(), t: 'arena', x: 0, y: 0, size: 250, shape: 'circle', wallH: 6, mat: 'sand', h: 0, rot: 0 });
    items.push({ id: nid(), t: 'hazard', x: 0, y: 0, size: 38, mat: 'acid', h: 1, rot: 0, tag: 'canyon-acid' });
    items.push({ id: nid(), t: 'boss', x: 0, y: 46, size: 16, rot: 0, title: ka ? 'უდაბნოს ჯავშან-ბოსი' : 'Wasteland Juggernaut' });

    // Canyon mountains framing the entire bowl
    for (let i = 0; i < 10; i++) {
      const a = (i / 10) * TAU;
      const dist = 215 + (i % 2) * 35;
      items.push({
        id: nid(),
        t: 'mount',
        x: Math.round(Math.cos(a) * dist),
        y: Math.round(Math.sin(a) * dist),
        size: 115 + (i % 3) * 24,
        h: 70 + (i % 3) * 25,
        rot: 0,
      });
    }

    // Rocks, bunkers, destructible depots & pines
    for (const [rx, ry, sz] of [[-78, 52, 22], [85, -45, 26], [-55, -80, 20], [65, 78, 24]]) {
      items.push({ id: nid(), t: 'rock', x: rx, y: ry, size: sz, h: sz * 0.65, rot: rx % 360 });
    }
    items.push({ id: nid(), t: 'bldg', x: -115, y: 0, w: 28, d: 38, h: 22, rot: 0, destructible: true });
    items.push({ id: nid(), t: 'bldg', x: 115, y: 0, w: 28, d: 38, h: 22, rot: 0, destructible: true });
    items.push({ id: nid(), t: 'bunker', x: 0, y: -88, w: 26, d: 14, h: 8, rot: 0, destructible: true });
    for (const [px, py] of [[-140, 95], [-130, 110], [140, 95], [132, 112], [-135, -105], [138, -100]]) {
      items.push({ id: nid(), t: 'pine', x: px, y: py, size: 12, rot: 0 });
    }

    // 6 Spawns + pickups + random traps
    for (let i = 0; i < 6; i++) {
      const a = (i / 6) * TAU;
      items.push({ id: nid(), t: 'spawn', x: Math.round(Math.cos(a) * 94), y: Math.round(Math.sin(a) * 94), size: 10, rot: Math.round(((a + Math.PI) * 180) / Math.PI) });
    }
    items.push({ id: nid(), t: 'weapon', x: -52, y: 0, size: 6, rot: 0, weapon: 'napalm' });
    items.push({ id: nid(), t: 'weapon', x: 52, y: 0, size: 6, rot: 0, weapon: 'ricochet' });
    items.push({ id: nid(), t: 'heal', x: 0, y: 98, size: 9, rot: 0 });
    items.push({ id: nid(), t: 'shield', x: 0, y: -52, size: 8, rot: 0 });

    for (const [tx, ty] of [[42, 42], [-42, -42], [68, -22], [-68, 22]]) {
      items.push({ id: nid(), t: 'rtrap', x: tx, y: ty, size: 12, rot: 0 });
    }
    items.push({ id: nid(), t: 'crusher', x: 0, y: 66, size: 20, h: 14, rot: 90 });
    items.push({ id: nid(), t: 'mine', x: -30, y: 60, size: 6, rot: 0 });
    items.push({ id: nid(), t: 'mine', x: 30, y: -60, size: 6, rot: 0 });

    // Secret bunker cave with Easter egg
    items.push({ id: nid(), t: 'secretwall', x: 112, y: 88, w: 22, h: 12, rot: 40, destructible: true, tag: 'canyon-secret' });
    items.push({
      id: nid(),
      t: 'easter',
      x: 128,
      y: 102,
      size: 6,
      rot: 0,
      hidden: true,
      tag: 'canyon-secret',
      title: ka ? 'უდაბნოს ოქროს ძრავი' : 'Golden Wasteland Engine',
      hint: ka ? 'კლდეებს შორის გაბზარული ბარიერი ჩრდილო-აღმოსავლეთით' : 'Break the cracked canyon barrier in the NE corner',
      reward: ka ? '+25% იარაღის ძალა' : '+25% Weapon Damage',
    });

    return {
      name: customName || (ka ? 'კანიონის დანგრევის არენა' : 'Demolition Wasteland'),
      mode: 'arena',
      laps: 1,
      next: id + 5,
      roads: [
        {
          id: nid(),
          name: ka ? 'კანიონის წრე' : 'Canyon Rim Trail',
          kind: 'sand',
          closed: true,
          pts: ringPts(0, 0, 128, 3, 22, 32),
          feats: [],
        },
      ],
      items,
    };
  }

  if (presetId === 'derby') {
    // Hybrid Figure-8 Racing + Combat Derby!
    const pts = [];
    const N = 48;
    for (let i = 0; i < N; i++) {
      const a = (i / N) * TAU;
      const x = Math.sin(a) * 190;
      const y = Math.sin(a) * Math.cos(a) * 155;
      const z = Math.sin(a) > 0 ? Math.max(0, Math.cos(a) * 8) : 0;
      pts.push([Math.round(x * 10) / 10, Math.round(y * 10) / 10, Math.round(z * 10) / 10, 32]);
    }
    const rId = nid();
    const items = [
      { id: nid(), t: 'start', x: 145, y: 55, size: 32, rot: 0, r: rId, s: 120, side: 0 },
      { id: nid(), t: 'crusher', x: 0, y: 0, size: 24, h: 16, rot: 45 },
      { id: nid(), t: 'rtrap', x: 115, y: -42, size: 12, rot: 0 },
      { id: nid(), t: 'rtrap', x: -115, y: 42, size: 12, rot: 0 },
      { id: nid(), t: 'weapon', x: 175, y: 0, size: 6, rot: 0, weapon: 'missile' },
      { id: nid(), t: 'weapon', x: -175, y: 0, size: 6, rot: 0, weapon: 'mg' },
      { id: nid(), t: 'heal', x: 95, y: 65, size: 8, rot: 0 },
      { id: nid(), t: 'shield', x: -95, y: -65, size: 8, rot: 0 },
      { id: nid(), t: 'spawn', x: 140, y: 60, size: 9, rot: 200 },
      { id: nid(), t: 'spawn', x: -140, y: -60, size: 9, rot: 20 },
      { id: nid(), t: 'spawn', x: 140, y: -60, size: 9, rot: 160 },
      { id: nid(), t: 'spawn', x: -140, y: 60, size: 9, rot: -20 },
      { id: nid(), t: 'bldg', x: 0, y: 125, w: 42, d: 24, h: 36, rot: 0, destructible: true },
      { id: nid(), t: 'bldg', x: 0, y: -125, w: 42, d: 24, h: 36, rot: 0, destructible: true },
      { id: nid(), t: 'mount', x: -240, y: 165, size: 125, h: 80, rot: 0 },
      { id: nid(), t: 'mount', x: 240, y: -165, size: 125, h: 80, rot: 0 },
      {
        id: nid(),
        t: 'easter',
        x: 0,
        y: 152,
        size: 6,
        rot: 0,
        hidden: true,
        title: ka ? 'დერბის საიდუმლო თასი' : 'Derby Secret Trophy',
        hint: ka ? 'ჩრდილოეთის ტრიბუნის შენობის უკან' : 'Hidden behind the North grandstand tower',
        reward: ka ? 'ტურბო-ბამპერი' : 'Spiked Turbo Bumper',
      },
    ];
    return {
      name: customName || (ka ? 'რვიანი დერბი (ჰიბრიდი)' : 'Figure-8 Destruction Derby'),
      mode: 'hybrid',
      laps: 3,
      next: id + 5,
      roads: [{ id: rId, name: ka ? 'რვიანი ტრასა' : 'Figure-8 Track', kind: 'asphalt', closed: true, pts, feats: [] }],
      items,
    };
  }

  return {
    name: customName || (ka ? 'ახალი არენა / ტრასა' : 'New Track / Arena'),
    mode: presetId === 'blank_arena' ? 'arena' : 'racing',
    laps: 3,
    next: 1,
    roads: [],
    items: [],
  };
}

// Bidirectional translation table for all built-in preset & default-track strings.
// User-authored custom names/notes are never touched.
const BUILTIN_PAIRS = [
  // Default track (CyberLands)
  ['CyberLands, ახლანდელი ტრასა', 'CyberLands Circuit'],
  ['მთავარი გზა', 'Main Track'],
  ['მოკლე გზა (კედელზე)', 'Wall Shortcut'],
  ['შემოვლითი გზა', 'Outer Detour'],
  ['ხის გზა სტარტთან', 'Start Wood Deck'],
  ['ხის გზა ხიდებისკენ', 'Bridge Wood Path'],
  // Coliseum preset
  ['საბრძოლო კოლიზეუმი (არენა)', 'Battle Coliseum Arena'],
  ['ტვისტედ კოლიზეუმი (არენა)', 'Battle Coliseum Arena'],
  ['ზედა საბრძოლო რგოლი', 'Upper Combat Ring'],
  ['ჩრდილოეთის პანდუსი', 'North Entry Ramp'],
  ['სამხრეთის პანდუსი', 'South Entry Ramp'],
  ['კოლიზეუმის საიდუმლო გვირგვინი', 'Coliseum Secret Crown'],
  ['ააფეთქე გაბზარული კედელი სამხრეთ-დასავლეთით', 'Blast the cracked SW wall to enter the secret alcove'],
  ['საიდუმლო ბოსის მანქანა', 'Unlocks Secret Boss Vehicle'],
  // Rooftop preset
  ['სახურავების ბრძოლა', 'Skyline Rooftop Havoc'],
  ['ცენტრალური ფოლადის ხიდი', 'Central Skybridge'],
  ['ჩრდილოეთის ესტაკადა', 'North Ramp Bridge'],
  ['სამხრეთის ესტაკადა', 'South Ramp Bridge'],
  ['სახურავის ვერტმფრენი ბოსი', 'Rooftop Gunship Boss'],
  ['ცათამბჯენის ოქროს ანტენა', 'Skyscraper Golden Spire'],
  ['გადახტი ჩრდილო-აღმოსავლეთის სახურავზე ჯამპ-პადით', 'Launch onto the NE skyscraper roof using jump pads'],
  ['უსასრულო ტურბო', 'Infinite Turbo Easter Egg'],
  // Wasteland preset
  ['კანიონის დანგრევის არენა', 'Demolition Wasteland'],
  ['კანიონის წრე', 'Canyon Rim Trail'],
  ['უდაბნოს ჯავშან-ბოსი', 'Wasteland Juggernaut'],
  ['უდაბნოს ოქროს ძრავი', 'Golden Wasteland Engine'],
  ['კლდეებს შორის გაბზარული ბარიერი ჩრდილო-აღმოსავლეთით', 'Break the cracked canyon barrier in the NE corner'],
  ['+25% იარაღის ძალა', '+25% Weapon Damage'],
  // Derby preset
  ['რვიანი დერბი (ჰიბრიდი)', 'Figure-8 Destruction Derby'],
  ['რვიანი ტრასა', 'Figure-8 Track'],
  ['დერბის საიდუმლო თასი', 'Derby Secret Trophy'],
  ['ჩრდილოეთის ტრიბუნის შენობის უკან', 'Hidden behind the North grandstand tower'],
  ['ტურბო-ბამპერი', 'Spiked Turbo Bumper'],
  // Blank defaults
  ['ახალი არენა / ტრასა', 'New Track / Arena'],
  ['ახალი რუკა', 'New Map'],
];

const KA_TO_EN = new Map(BUILTIN_PAIRS);
const EN_TO_KA = new Map(BUILTIN_PAIRS.map(([ka, en]) => [en, ka]));

const PREFIX_PAIRS = [
  ['გზა ', 'Road '],
  ['წრე ', 'Loop '],
  ['მინდორი ', 'Field '],
  ['მდინარე ', 'River '],
  ['ლიანდაგი ', 'Rail '],
  ['შემაერთებელი ', 'Connector '],
];

function translateBuiltInText(val, targetLang) {
  if (typeof val !== 'string' || !val) return val;
  const map = targetLang === 'en' ? KA_TO_EN : EN_TO_KA;
  if (map.has(val)) return map.get(val);
  for (const [kaPref, enPref] of PREFIX_PAIRS) {
    const from = targetLang === 'en' ? kaPref : enPref;
    const to = targetLang === 'en' ? enPref : kaPref;
    if (val.startsWith(from) && /^\d+$/.test(val.slice(from.length))) {
      return to + val.slice(from.length);
    }
  }
  return val;
}

export function localizeBuiltInDoc(doc, targetLang) {
  if (!doc || typeof doc !== 'object') return false;
  let changed = false;
  const nextName = translateBuiltInText(doc.name, targetLang);
  if (nextName !== doc.name) { doc.name = nextName; changed = true; }
  for (const r of doc.roads || []) {
    const rn = translateBuiltInText(r.name, targetLang);
    if (rn !== r.name) { r.name = rn; changed = true; }
  }
  for (const it of doc.items || []) {
    for (const k of ['title', 'hint', 'reward']) {
      if (it[k]) {
        const nv = translateBuiltInText(it[k], targetLang);
        if (nv !== it[k]) { it[k] = nv; changed = true; }
      }
    }
  }
  return changed;
}
