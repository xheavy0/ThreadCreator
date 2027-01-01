//! Playable Twisted Metal Arena & Racing Preset Generators + Bilingual Built-In Localization.

use crate::catalog::spawn_tint;
use crate::i18n::Lang;
use crate::track::TrackDoc;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;

fn r1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

fn ring_pts(cx: f64, cy: f64, r: f64, z: f64, w: f64, count: usize) -> Vec<Vec<f64>> {
    (0..count)
        .map(|i| {
            let a = (i as f64 / count as f64) * TAU;
            vec![r1(cx + a.cos() * r), r1(cy + a.sin() * r), z, w]
        })
        .collect()
}

fn line_pts(x0: f64, y0: f64, z0: f64, x1: f64, y1: f64, z1: f64, w: f64, steps: usize) -> Vec<Vec<f64>> {
    (0..=steps)
        .map(|i| {
            let t = i as f64 / steps as f64;
            vec![r1(x0 + (x1 - x0) * t), r1(y0 + (y1 - y0) * t), r1(z0 + (z1 - z0) * t), w]
        })
        .collect()
}

pub fn build_preset(preset_id: &str, lang: Lang, custom_name: &str) -> Value {
    build_preset_json(preset_id, lang, custom_name)
}

pub fn build_preset_json(preset_id: &str, lang: Lang, custom_name: &str) -> Value {
    let ka = lang.is_ka();
    let mut id: u64 = 1;
    let mut nid = || {
        let cur = id;
        id += 1;
        cur
    };

    if preset_id == "coliseum" {
        let mut items: Vec<Value> = Vec::new();
        items.push(json!({"id": nid(), "t": "arena", "x": 0, "y": 0, "size": 220, "shape": "oct", "wallH": 14, "mat": "concrete", "rot": 0, "h": 0}));
        items.push(json!({"id": nid(), "t": "hazard", "x": 0, "y": 0, "size": 34, "mat": "lava", "h": 1.5, "rot": 0, "tag": "pit-trap"}));
        items.push(json!({"id": nid(), "t": "crusher", "x": 0, "y": 0, "size": 22, "h": 16, "rot": 0, "tag": "pit-trap"}));

        for i in 0..8 {
            let a = (i as f64 / 8.0) * TAU + std::f64::consts::PI / 8.0;
            let dist = 78.0;
            items.push(json!({
                "id": nid(), "t": "spawn",
                "x": (a.cos() * dist).round(), "y": (a.sin() * dist).round(),
                "size": 10, "rot": (((a + std::f64::consts::PI).to_degrees()) % 360.0).round()
            }));
        }

        let weapons = ["missile", "homing", "napalm", "freeze"];
        for (i, w) in weapons.iter().enumerate() {
            let a = (i as f64 / 4.0) * TAU;
            items.push(json!({"id": nid(), "t": "weapon", "x": (a.cos() * 52.0).round(), "y": (a.sin() * 52.0).round(), "size": 6, "rot": 0, "weapon": w}));
        }
        items.push(json!({"id": nid(), "t": "heal", "x": 0, "y": 128, "size": 9, "rot": 0}));
        items.push(json!({"id": nid(), "t": "heal", "x": 0, "y": -128, "size": 9, "rot": 0}));
        items.push(json!({"id": nid(), "t": "shield", "x": 128, "y": 0, "size": 8, "rot": 0}));
        items.push(json!({"id": nid(), "t": "shield", "x": -128, "y": 0, "size": 8, "rot": 0}));

        items.push(json!({"id": nid(), "t": "portal", "x": -45, "y": 45, "size": 10, "rot": 45, "pair": "A"}));
        items.push(json!({"id": nid(), "t": "portal", "x": 128, "y": 85, "size": 10, "rot": 225, "pair": "A"}));
        items.push(json!({"id": nid(), "t": "portal", "x": 45, "y": -45, "size": 10, "rot": 225, "pair": "B"}));
        items.push(json!({"id": nid(), "t": "portal", "x": -128, "y": -85, "size": 10, "rot": 45, "pair": "B"}));

        items.push(json!({"id": nid(), "t": "jpad", "x": 35, "y": 35, "size": 10, "h": 18, "rot": 45}));
        items.push(json!({"id": nid(), "t": "jpad", "x": -35, "y": -35, "size": 10, "h": 18, "rot": 225}));

        for (bx, by, rot) in [(-58, 0, 0), (58, 0, 0), (0, -58, 90), (0, 58, 90)] {
            items.push(json!({"id": nid(), "t": "bunker", "x": bx, "y": by, "w": 18, "d": 10, "h": 7, "rot": rot, "destructible": true}));
        }
        for (tx, ty) in [(-170, -145), (170, -145), (170, 145), (-170, 145)] {
            items.push(json!({"id": nid(), "t": "bldg", "x": tx, "y": ty, "w": 34, "d": 34, "h": 52, "rot": 45, "destructible": true}));
        }

        items.push(json!({"id": nid(), "t": "rtrap", "x": 42, "y": 12, "size": 12, "rot": 0}));
        items.push(json!({"id": nid(), "t": "rtrap", "x": -42, "y": -12, "size": 12, "rot": 0}));
        items.push(json!({"id": nid(), "t": "flame", "x": 26, "y": -26, "size": 9, "rot": 0}));
        items.push(json!({"id": nid(), "t": "flame", "x": -26, "y": 26, "size": 9, "rot": 0}));
        items.push(json!({"id": nid(), "t": "mine", "x": 64, "y": 64, "size": 6, "rot": 0}));
        items.push(json!({"id": nid(), "t": "mine", "x": -64, "y": -64, "size": 6, "rot": 0}));

        items.push(json!({"id": nid(), "t": "secretwall", "x": -96, "y": -62, "w": 22, "h": 12, "rot": -35, "destructible": true, "tag": "vault-door"}));
        items.push(json!({
            "id": nid(), "t": "easter", "x": -112, "y": -74, "size": 6, "rot": 0, "hidden": true, "tag": "vault-door",
            "title": if ka { "კოლიზეუმის საიდუმლო გვირგვინი" } else { "Coliseum Secret Crown" },
            "hint": if ka { "ააფეთქე გაბზარული კედელი სამხრეთ-დასავლეთით" } else { "Blast the cracked SW wall to enter the secret alcove" },
            "reward": if ka { "საიდუმლო ბოსის მანქანა" } else { "Unlocks Secret Boss Vehicle" }
        }));
        items.push(json!({"id": nid(), "t": "switch", "x": 0, "y": 92, "size": 7, "rot": 0, "targetTag": "pit-trap"}));

        for (mx, my, sz, mh) in [(-260, 210, 140, 95), (250, 220, 150, 105), (270, -200, 135, 88), (-255, -210, 145, 92), (0, 285, 130, 82)] {
            items.push(json!({"id": nid(), "t": "mount", "x": mx, "y": my, "size": sz, "h": mh, "rot": 0}));
        }

        let roads = vec![
            json!({"id": nid(), "name": if ka { "ზედა საბრძოლო რგოლი" } else { "Upper Combat Ring" }, "kind": "asphalt", "closed": true, "pts": ring_pts(0.0, 0.0, 142.0, 16.0, 24.0, 36), "feats": []}),
            json!({"id": nid(), "name": if ka { "ჩრდილოეთის პანდუსი" } else { "North Entry Ramp" }, "kind": "metal", "closed": false, "pts": line_pts(0.0, 74.0, 0.0, 0.0, 138.0, 16.0, 18.0, 6), "feats": []}),
            json!({"id": nid(), "name": if ka { "სამხრეთის პანდუსი" } else { "South Entry Ramp" }, "kind": "metal", "closed": false, "pts": line_pts(0.0, -74.0, 0.0, 0.0, -138.0, 16.0, 18.0, 6), "feats": []}),
        ];

        return json!({
            "name": if !custom_name.is_empty() { custom_name } else if ka { "საბრძოლო კოლიზეუმი (არენა)" } else { "Battle Coliseum Arena" },
            "mode": "arena",
            "laps": 1,
            "next": id + 5,
            "roads": roads,
            "items": items
        });
    }

    if preset_id == "rooftop" {
        let mut items: Vec<Value> = Vec::new();
        items.push(json!({"id": nid(), "t": "arena", "x": -95, "y": 0, "size": 120, "w": 125, "d": 115, "shape": "rect", "wallH": 6, "mat": "asphalt", "h": 24, "rot": 0}));
        items.push(json!({"id": nid(), "t": "arena", "x": 95, "y": 0, "size": 120, "w": 125, "d": 115, "shape": "rect", "wallH": 6, "mat": "asphalt", "h": 24, "rot": 0}));
        items.push(json!({"id": nid(), "t": "arena", "x": 0, "y": 125, "size": 105, "w": 130, "d": 90, "shape": "rect", "wallH": 5, "mat": "metal", "h": 32, "rot": 0}));
        items.push(json!({"id": nid(), "t": "arena", "x": 0, "y": -120, "size": 100, "w": 115, "d": 88, "shape": "rect", "wallH": 5, "mat": "concrete", "h": 20, "rot": 0}));

        for (bx, by, bw, bd, bh) in [(-185, 90, 44, 44, 88), (185, 90, 46, 42, 95), (-185, -95, 42, 46, 76), (185, -95, 48, 44, 82), (-95, 25, 24, 24, 42), (95, -25, 24, 24, 42)] {
            items.push(json!({"id": nid(), "t": "bldg", "x": bx, "y": by, "w": bw, "d": bd, "h": bh, "rot": 0, "destructible": true}));
        }
        for (sx, sy, rot) in [(-130, -35, 25), (-130, 35, -25), (130, -35, 155), (130, 35, -155), (0, 150, -90), (0, -145, 90)] {
            items.push(json!({"id": nid(), "t": "spawn", "x": sx, "y": sy, "size": 10, "rot": rot}));
        }
        items.push(json!({"id": nid(), "t": "jpad", "x": -45, "y": 0, "size": 11, "h": 22, "rot": 0}));
        items.push(json!({"id": nid(), "t": "jpad", "x": 45, "y": 0, "size": 11, "h": 22, "rot": 180}));
        items.push(json!({"id": nid(), "t": "portal", "x": -95, "y": -38, "size": 10, "rot": 0, "pair": "A"}));
        items.push(json!({"id": nid(), "t": "portal", "x": 0, "y": 125, "size": 10, "rot": 180, "pair": "A"}));
        items.push(json!({"id": nid(), "t": "weapon", "x": 0, "y": 115, "size": 6, "rot": 0, "weapon": "homing"}));
        items.push(json!({"id": nid(), "t": "weapon", "x": 0, "y": -115, "size": 6, "rot": 0, "weapon": "lightning"}));
        items.push(json!({"id": nid(), "t": "heal", "x": -95, "y": 0, "size": 9, "rot": 0}));
        items.push(json!({"id": nid(), "t": "shield", "x": 95, "y": 0, "size": 9, "rot": 0}));
        items.push(json!({"id": nid(), "t": "rtrap", "x": -75, "y": 20, "size": 12, "rot": 0}));
        items.push(json!({"id": nid(), "t": "rtrap", "x": 75, "y": -20, "size": 12, "rot": 0}));
        items.push(json!({"id": nid(), "t": "laser", "x": 0, "y": 0, "size": 16, "rot": 0}));
        items.push(json!({"id": nid(), "t": "flame", "x": 25, "y": 125, "size": 9, "rot": 0}));
        items.push(json!({"id": nid(), "t": "mine", "x": -25, "y": -120, "size": 6, "rot": 0}));
        items.push(json!({"id": nid(), "t": "boss", "x": 0, "y": 145, "size": 16, "rot": 0, "title": if ka { "სახურავის ვერტმფრენი ბოსი" } else { "Rooftop Gunship Boss" }}));
        items.push(json!({
            "id": nid(), "t": "easter", "x": 185, "y": 90, "size": 6, "rot": 0, "hidden": true,
            "title": if ka { "ცათამბჯენის ოქროს ანტენა" } else { "Skyscraper Golden Spire" },
            "hint": if ka { "გადახტი ჩრდილო-აღმოსავლეთის სახურავზე ჯამპ-პადით" } else { "Launch onto the NE skyscraper roof using jump pads" },
            "reward": if ka { "უსასრულო ტურბო" } else { "Infinite Turbo Easter Egg" }
        }));

        let roads = vec![
            json!({"id": nid(), "name": if ka { "ცენტრალური ფოლადის ხიდი" } else { "Central Skybridge" }, "kind": "metal", "closed": false, "pts": line_pts(-42.0, 0.0, 24.0, 42.0, 0.0, 24.0, 18.0, 6), "feats": [{"id": nid(), "t": "brs", "a": 5, "b": 78, "h": 0}]}),
            json!({"id": nid(), "name": if ka { "ჩრდილოეთის ესტაკადა" } else { "North Ramp Bridge" }, "kind": "metal", "closed": false, "pts": line_pts(-65.0, 48.0, 24.0, -22.0, 92.0, 32.0, 16.0, 6), "feats": []}),
            json!({"id": nid(), "name": if ka { "სამხრეთის ესტაკადა" } else { "South Ramp Bridge" }, "kind": "metal", "closed": false, "pts": line_pts(65.0, -48.0, 24.0, 22.0, -88.0, 20.0, 16.0, 6), "feats": []}),
        ];

        return json!({
            "name": if !custom_name.is_empty() { custom_name } else if ka { "სახურავების ბრძოლა" } else { "Skyline Rooftop Havoc" },
            "mode": "arena",
            "laps": 1,
            "next": id + 5,
            "roads": roads,
            "items": items
        });
    }

    if preset_id == "wasteland" {
        let mut items: Vec<Value> = Vec::new();
        items.push(json!({"id": nid(), "t": "arena", "x": 0, "y": 0, "size": 250, "shape": "circle", "wallH": 6, "mat": "sand", "h": 0, "rot": 0}));
        items.push(json!({"id": nid(), "t": "hazard", "x": 0, "y": 0, "size": 38, "mat": "acid", "h": 1, "rot": 0, "tag": "canyon-acid"}));
        items.push(json!({"id": nid(), "t": "boss", "x": 0, "y": 46, "size": 16, "rot": 0, "title": if ka { "უდაბნოს ჯავშან-ბოსი" } else { "Wasteland Juggernaut" }}));

        for i in 0..10 {
            let a = (i as f64 / 10.0) * TAU;
            let dist = 215.0 + ((i % 2) as f64) * 35.0;
            items.push(json!({"id": nid(), "t": "mount", "x": (a.cos() * dist).round(), "y": (a.sin() * dist).round(), "size": 115 + (i % 3) * 24, "h": 70 + (i % 3) * 25, "rot": 0}));
        }
        for (rx, ry, sz) in [(-78, 52, 22), (85, -45, 26), (-55, -80, 20), (65, 78, 24)] {
            items.push(json!({"id": nid(), "t": "rock", "x": rx, "y": ry, "size": sz, "h": sz as f64 * 0.65, "rot": rx % 360}));
        }
        items.push(json!({"id": nid(), "t": "bldg", "x": -115, "y": 0, "w": 28, "d": 38, "h": 22, "rot": 0, "destructible": true}));
        items.push(json!({"id": nid(), "t": "bldg", "x": 115, "y": 0, "w": 28, "d": 38, "h": 22, "rot": 0, "destructible": true}));
        items.push(json!({"id": nid(), "t": "bunker", "x": 0, "y": -88, "w": 26, "d": 14, "h": 8, "rot": 0, "destructible": true}));
        for (px, py) in [(-140, 95), (-130, 110), (140, 95), (132, 112), (-135, -105), (138, -100)] {
            items.push(json!({"id": nid(), "t": "pine", "x": px, "y": py, "size": 12, "rot": 0}));
        }
        for i in 0..6 {
            let a = (i as f64 / 6.0) * TAU;
            items.push(json!({"id": nid(), "t": "spawn", "x": (a.cos() * 94.0).round(), "y": (a.sin() * 94.0).round(), "size": 10, "rot": ((a + std::f64::consts::PI).to_degrees()).round()}));
        }
        items.push(json!({"id": nid(), "t": "weapon", "x": -52, "y": 0, "size": 6, "rot": 0, "weapon": "napalm"}));
        items.push(json!({"id": nid(), "t": "weapon", "x": 52, "y": 0, "size": 6, "rot": 0, "weapon": "ricochet"}));
        items.push(json!({"id": nid(), "t": "heal", "x": 0, "y": 98, "size": 9, "rot": 0}));
        items.push(json!({"id": nid(), "t": "shield", "x": 0, "y": -52, "size": 8, "rot": 0}));
        for (tx, ty) in [(42, 42), (-42, -42), (68, -22), (-68, 22)] {
            items.push(json!({"id": nid(), "t": "rtrap", "x": tx, "y": ty, "size": 12, "rot": 0}));
        }
        items.push(json!({"id": nid(), "t": "crusher", "x": 0, "y": 66, "size": 20, "h": 14, "rot": 90}));
        items.push(json!({"id": nid(), "t": "mine", "x": -30, "y": 60, "size": 6, "rot": 0}));
        items.push(json!({"id": nid(), "t": "mine", "x": 30, "y": -60, "size": 6, "rot": 0}));
        items.push(json!({"id": nid(), "t": "secretwall", "x": 112, "y": 88, "w": 22, "h": 12, "rot": 40, "destructible": true, "tag": "canyon-secret"}));
        items.push(json!({
            "id": nid(), "t": "easter", "x": 128, "y": 102, "size": 6, "rot": 0, "hidden": true, "tag": "canyon-secret",
            "title": if ka { "უდაბნოს ოქროს ძრავი" } else { "Golden Wasteland Engine" },
            "hint": if ka { "კლდეებს შორის გაბზარული ბარიერი ჩრდილო-აღმოსავლეთით" } else { "Break the cracked canyon barrier in the NE corner" },
            "reward": if ka { "+25% იარაღის ძალა" } else { "+25% Weapon Damage" }
        }));

        let canyon_road_id = nid();
        return json!({
            "name": if !custom_name.is_empty() { custom_name } else if ka { "კანიონის დანგრევის არენა" } else { "Demolition Wasteland" },
            "mode": "arena",
            "biome": "desert",
            "laps": 1,
            "next": id + 5,
            "roads": [{"id": canyon_road_id, "name": if ka { "კანიონის წრე" } else { "Canyon Rim Trail" }, "kind": "sand", "closed": true, "pts": ring_pts(0.0, 0.0, 128.0, 3.0, 22.0, 32), "feats": []}],
            "items": items
        });
    }

    if preset_id == "derby" {
        let mut pts = Vec::new();
        let n = 48;
        for i in 0..n {
            let a = (i as f64 / n as f64) * TAU;
            let x = a.sin() * 190.0;
            let y = a.sin() * a.cos() * 155.0;
            let z = if a.sin() > 0.0 { (a.cos() * 8.0).max(0.0) } else { 0.0 };
            pts.push(vec![r1(x), r1(y), r1(z), 32.0]);
        }
        let r_id = nid();
        let items = vec![
            json!({"id": nid(), "t": "start", "x": 145, "y": 55, "size": 32, "rot": 0, "r": r_id, "s": 120, "side": 0}),
            json!({"id": nid(), "t": "crusher", "x": 0, "y": 0, "size": 24, "h": 16, "rot": 45}),
            json!({"id": nid(), "t": "rtrap", "x": 115, "y": -42, "size": 12, "rot": 0}),
            json!({"id": nid(), "t": "rtrap", "x": -115, "y": 42, "size": 12, "rot": 0}),
            json!({"id": nid(), "t": "weapon", "x": 175, "y": 0, "size": 6, "rot": 0, "weapon": "missile"}),
            json!({"id": nid(), "t": "weapon", "x": -175, "y": 0, "size": 6, "rot": 0, "weapon": "mg"}),
            json!({"id": nid(), "t": "heal", "x": 95, "y": 65, "size": 8, "rot": 0}),
            json!({"id": nid(), "t": "shield", "x": -95, "y": -65, "size": 8, "rot": 0}),
            json!({"id": nid(), "t": "spawn", "x": 140, "y": 60, "size": 9, "rot": 200}),
            json!({"id": nid(), "t": "spawn", "x": -140, "y": -60, "size": 9, "rot": 20}),
            json!({"id": nid(), "t": "spawn", "x": 140, "y": -60, "size": 9, "rot": 160}),
            json!({"id": nid(), "t": "spawn", "x": -140, "y": 60, "size": 9, "rot": -20}),
            json!({"id": nid(), "t": "bldg", "x": 0, "y": 125, "w": 42, "d": 24, "h": 36, "rot": 0, "destructible": true}),
            json!({"id": nid(), "t": "bldg", "x": 0, "y": -125, "w": 42, "d": 24, "h": 36, "rot": 0, "destructible": true}),
            json!({"id": nid(), "t": "mount", "x": -240, "y": 165, "size": 125, "h": 80, "rot": 0}),
            json!({"id": nid(), "t": "mount", "x": 240, "y": -165, "size": 125, "h": 80, "rot": 0}),
            json!({
                "id": nid(), "t": "easter", "x": 0, "y": 152, "size": 6, "rot": 0, "hidden": true,
                "title": if ka { "დერბის საიდუმლო თასი" } else { "Derby Secret Trophy" },
                "hint": if ka { "ჩრდილოეთის ტრიბუნის შენობის უკან" } else { "Hidden behind the North grandstand tower" },
                "reward": if ka { "ტურბო-ბამპერი" } else { "Spiked Turbo Bumper" }
            }),
        ];
        return json!({
            "name": if !custom_name.is_empty() { custom_name } else if ka { "რვიანი დერბი (ჰიბრიდი)" } else { "Figure-8 Destruction Derby" },
            "mode": "hybrid",
            "laps": 3,
            "next": id + 5,
            "roads": [{"id": r_id, "name": if ka { "რვიანი ტრასა" } else { "Figure-8 Track" }, "kind": "asphalt", "closed": true, "pts": pts, "feats": []}],
            "items": items
        });
    }

    json!({
        "name": if !custom_name.is_empty() { custom_name } else if ka { "ახალი რუკა" } else { "New Map" },
        "mode": if preset_id == "blank_arena" { "arena" } else { "racing" },
        "laps": if preset_id == "blank_arena" { 1 } else { 3 },
        "next": 1,
        "roads": [],
        "items": []
    })
}

const BUILTIN_PAIRS: &[(&str, &str)] = &[
    ("CyberLands, ახლანდელი ტრასა", "CyberLands Circuit"),
    ("მთავარი გზა", "Main Track"),
    ("მოკლე გზა (კედელზე)", "Wall Shortcut"),
    ("შემოვლითი გზა", "Outer Detour"),
    ("ხის გზა სტარტთან", "Start Wood Deck"),
    ("ხის გზა ხიდებისკენ", "Bridge Wood Path"),
    ("საბრძოლო კოლიზეუმი (არენა)", "Battle Coliseum Arena"),
    ("ზედა საბრძოლო რგოლი", "Upper Combat Ring"),
    ("ჩრდილოეთის პანდუსი", "North Entry Ramp"),
    ("სამხრეთის პანდუსი", "South Entry Ramp"),
    ("კოლიზეუმის საიდუმლო გვირგვინი", "Coliseum Secret Crown"),
    ("სახურავების ბრძოლა", "Skyline Rooftop Havoc"),
    ("ცენტრალური ფოლადის ხიდი", "Central Skybridge"),
    ("ჩრდილოეთის ესტაკადა", "North Ramp Bridge"),
    ("სამხრეთის ესტაკადა", "South Ramp Bridge"),
    ("კანიონის დანგრევის არენა", "Demolition Wasteland"),
    ("კანიონის წრე", "Canyon Rim Trail"),
    ("რვიანი დერბი (ჰიბრიდი)", "Figure-8 Destruction Derby"),
    ("რვიანი ტრასა", "Figure-8 Track"),
    ("ახალი რუკა", "New Map"),
];

pub fn translate_builtin(val: &str, target: Lang) -> String {
    for &(ka, en) in BUILTIN_PAIRS {
        if target == Lang::En && val == ka {
            return en.to_string();
        }
        if target == Lang::Ka && val == en {
            return ka.to_string();
        }
    }
    val.to_string()
}

pub fn localize_doc(doc: &mut TrackDoc, target: Lang) {
    doc.name = translate_builtin(&doc.name, target);
    for r in &mut doc.roads {
        r.name = translate_builtin(&r.name, target);
    }
    for it in &mut doc.items {
        if let Some(ref title) = it.title {
            it.title = Some(translate_builtin(title, target));
        }
    }
}

#[derive(Debug, Clone, Default, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArenaCounts {
    pub spawns: usize,
    pub weapons: usize,
    pub heals: usize,
    pub shields: usize,
    pub traps: usize,
    pub portals: usize,
    pub easter: usize,
    pub secret_walls: usize,
    pub destructibles: usize,
    pub world: usize,
    pub arenas: usize,
}

#[derive(Debug, Clone, Default)]
pub struct ArenaAnalysis {
    pub counts: ArenaCounts,
    pub warnings: Vec<String>,
}

pub fn analyze_arena(doc: &TrackDoc, lang: Lang) -> ArenaAnalysis {
    let mut counts = ArenaCounts::default();
    let mut portals: HashMap<String, usize> = HashMap::new();
    let mut tags: HashSet<String> = HashSet::new();
    let mut switches: Vec<String> = Vec::new();

    for it in &doc.items {
        if let Some(ref tag) = it.tag {
            if !tag.is_empty() {
                tags.insert(tag.clone());
            }
        }
        if it.destructible == Some(true) {
            counts.destructibles += 1;
        }
        let t = it.t.as_str();
        if t == "spawn" || spawn_tint(t).is_some() {
            counts.spawns += 1;
        } else if t == "weapon" {
            counts.weapons += 1;
        } else if t == "heal" {
            counts.heals += 1;
        } else if t == "shield" {
            counts.shields += 1;
        } else if t == "easter" {
            counts.easter += 1;
        } else if t == "secretwall" {
            counts.secret_walls += 1;
        } else if t == "arena" {
            counts.arenas += 1;
        } else if t == "portal" {
            counts.portals += 1;
            let p = it.pair.clone().unwrap_or_else(|| "A".to_string());
            *portals.entry(p).or_insert(0) += 1;
        } else if t == "switch" {
            if let Some(ref tgt) = it.target_tag {
                if !tgt.is_empty() {
                    switches.push(tgt.clone());
                }
            }
        }
        if matches!(t, "saw" | "laser" | "thorns" | "cata" | "rtrap" | "mine" | "flame" | "crusher" | "hazard") {
            counts.traps += 1;
        }
        if matches!(t, "mount" | "rock" | "bldg" | "bunker" | "wall") {
            counts.world += 1;
        }
    }

    let mut warnings = Vec::new();
    let ka = lang.is_ka();
    if doc.mode != "racing" {
        if counts.spawns < 4 {
            warnings.push(if ka {
                "არენისთვის რეკომენდებულია მინიმუმ 4 მანქანის სპაუნი.".to_string()
            } else {
                "Recommended at least 4 vehicle spawn points for arena combat.".to_string()
            });
        }
        if counts.heals + counts.shields == 0 {
            warnings.push(if ka {
                "დაამატე რემონტის ან ფარის პიკაპი არენის ბალანსისთვის.".to_string()
            } else {
                "Add a Repair (Health) or Shield station to balance arena fights.".to_string()
            });
        }
        if counts.weapons == 0 {
            warnings.push(if ka {
                "დაამატე იარაღის პიკაპები საბრძოლო არენაზე.".to_string()
            } else {
                "Place Weapon pickups across risk/reward lanes.".to_string()
            });
        }
    }
    for (pair, cnt) in &portals {
        if *cnt < 2 {
            warnings.push(if ka {
                format!("პორტალ „{pair}“-ს მეწყვილე არ აქვს — დადგი მეორე „{pair}“ პორტალი.")
            } else {
                format!("Portal \"{pair}\" has no partner — place a second \"{pair}\" portal.")
            });
        }
    }
    for tgt in &switches {
        if !tags.contains(tgt) {
            warnings.push(if ka {
                format!("ჩამრთველის ტეგი „{tgt}“ არცერთ ობიექტს არ ემთხვევა.")
            } else {
                format!("Switch target tag \"{tgt}\" does not match any object tag.")
            });
        }
    }

    ArenaAnalysis { counts, warnings }
}
