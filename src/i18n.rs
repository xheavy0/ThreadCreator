//! Complete bilingual localization catalog (Georgian `ka` & English `en`) for ThreadCreator.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Ka,
    En,
}

impl Lang {
    pub fn from_code(s: &str) -> Self {
        if s == "en" { Lang::En } else { Lang::Ka }
    }
    pub fn code(self) -> &'static str {
        match self {
            Lang::Ka => "ka",
            Lang::En => "en",
        }
    }
    pub fn as_str(self) -> &'static str {
        self.code()
    }
    pub fn is_ka(self) -> bool {
        self == Lang::Ka
    }
}

pub fn pick<'a>(lang: Lang, ka: &'a str, en: &'a str) -> &'a str {
    if lang.is_ka() { ka } else { en }
}

pub fn unit_m(lang: Lang) -> &'static str {
    pick(lang, "მ", "m")
}

pub fn mode_name(lang: Lang, mode: &str) -> &'static str {
    match mode {
        "arena" => pick(lang, "არენა", "Arena"),
        "hybrid" => pick(lang, "ჰიბრიდი", "Hybrid"),
        _ => pick(lang, "რბოლა", "Racing"),
    }
}

pub fn menu_name<'a>(lang: Lang, id: &'a str) -> &'a str {
    match id {
        "file" => pick(lang, "ფაილი", "File"),
        "edit" => pick(lang, "რედაქტირება", "Edit"),
        "add" => pick(lang, "დამატება", "Add"),
        "view" => pick(lang, "ხედი", "View"),
        "window" => pick(lang, "ფანჯარა", "Window"),
        "settings" => pick(lang, "პარამეტრები", "Settings"),
        "help" => pick(lang, "დახმარება", "Help"),
        _ => id,
    }
}

pub fn group_name<'a>(lang: Lang, id: &'a str) -> &'a str {
    match id {
        "road" => pick(lang, "გზა და ზედაპირი", "Road & Surface"),
        "arena" => pick(lang, "არენის ბაქანი და კედელი", "Arena Floor & Walls"),
        "elev" => pick(lang, "სიმაღლე და ნახტომები", "Elevation & Jumps"),
        "bridge" => pick(lang, "ხიდები და გვირაბი", "Bridges & Tunnel"),
        "world" => pick(lang, "მთები, წყალი და რკინიგზა", "Mountains, Water & Rail"),
        "blockout" => pick(lang, "ნაგებობები და ბლოკები", "Structures & Blocks"),
        "vfx" => pick(lang, "ეფექტები და ამინდი", "Effects & Weather"),
        "combat" => pick(lang, "ბრძოლა", "Combat"),
        "traps" => pick(lang, "ტრეპები და საფრთხეები", "Traps & Hazards"),
        "secrets" => pick(lang, "ისტერ ეგები და საიდუმლოებები", "Easter Eggs & Secrets"),
        "prizes" => pick(lang, "სტარტი, ფინიში და ბონუსები", "Start, Finish & Pickups"),
        "blueprint" => pick(lang, "ზონები, კამერები და პინები", "Zones, Cameras & Pins"),
        "measure" => pick(lang, "გაზომვა და წარწერა", "Measure & Note"),
        "erase" => pick(lang, "საშლელი", "Eraser"),
        "parents" => pick(lang, "ფერენტ ჯგუფები", "Parent Groups"),
        "roads" => pick(lang, "გზები", "Roads"),
        _ => id,
    }
}

pub fn kind_name<'a>(lang: Lang, k: &'a str) -> &'a str {
    match k {
        "earth" => pick(lang, "მიწის გზა", "Dirt Road"),
        "wood" => pick(lang, "ხის გზა", "Wood Road"),
        "stone" => pick(lang, "ქვის გზა", "Stone Road"),
        "asphalt" => pick(lang, "ასფალტი", "Asphalt"),
        "metal" => pick(lang, "ფოლადი", "Steel Deck"),
        "sand" => pick(lang, "ქვიშა", "Sand Track"),
        "field" => pick(lang, "მინდორი", "Field"),
        "river" => pick(lang, "მდინარე", "River"),
        "rail" => pick(lang, "ლიანდაგი", "Railway"),
        "ball" => pick(lang, "ბურთის გზა", "Ball way"),
        _ => k,
    }
}

pub fn cond_name(lang: Lang, c: &str) -> &'static str {
    match c {
        "wet" => pick(lang, "სველი", "Wet"),
        "ice" => pick(lang, "გაყინული", "Frozen"),
        _ => pick(lang, "მშრალი", "Dry"),
    }
}

pub fn mood_name(lang: Lang, m: &str) -> &'static str {
    match m {
        "sunset" => pick(lang, "დაისი", "Sunset"),
        "night" => pick(lang, "ღამე", "Night"),
        "neon" => pick(lang, "ნეონი", "Neon"),
        "fog" => pick(lang, "ნისლი", "Fog"),
        _ => pick(lang, "დღე", "Day"),
    }
}

pub fn biome_name(lang: Lang, b: &str) -> &'static str {
    match b {
        "desert" => pick(lang, "უდაბნო", "Desert"),
        "arctic" => pick(lang, "არქტიკა", "Arctic"),
        "urban" => pick(lang, "ქალაქი", "Urban"),
        "volcanic" => pick(lang, "ვულკანი", "Volcanic"),
        _ => pick(lang, "ბუნება", "Nature"),
    }
}

pub fn weather_name(lang: Lang, w: &str) -> &'static str {
    match w {
        "rain" => pick(lang, "წვიმა", "Rain"),
        "snow" => pick(lang, "თოვლი", "Snow"),
        "lightning" => pick(lang, "ელვა", "Lightning"),
        "storm" => pick(lang, "ქარიშხალი", "Storm"),
        _ => pick(lang, "მშრალი", "Clear"),
    }
}

pub fn liq_name(lang: Lang, l: &str) -> &'static str {
    match l {
        "lava" => pick(lang, "ლავა", "Lava"),
        "acid" => pick(lang, "მჟავა", "Acid"),
        "poison" => pick(lang, "შხამი", "Poison"),
        "oil" => pick(lang, "ნავთობი", "Oil"),
        "mud" => pick(lang, "ტალახი", "Mud"),
        "swamp" => pick(lang, "ჭაობი", "Swamp"),
        "custom" => pick(lang, "საკუთარი ფერი", "Own color"),
        _ => pick(lang, "წყალი", "Water"),
    }
}

pub fn liquid_name(lang: Lang, l: &str) -> &'static str {
    liq_name(lang, l)
}

pub fn hazard_mat_name(lang: Lang, m: &str) -> &'static str {
    match m {
        "acid" => pick(lang, "მჟავა", "Acid"),
        "electric" => pick(lang, "დენი", "Electric"),
        "fire" => pick(lang, "ცეცხლი", "Fire"),
        "spikes" => pick(lang, "ეკლები", "Spikes"),
        "void" => pick(lang, "უფსკრული", "Void"),
        _ => pick(lang, "ლავა", "Lava"),
    }
}

pub fn priority_name(lang: Lang, p: &str) -> &'static str {
    match p {
        "hero" => pick(lang, "მთავარი (Hero)", "Hero"),
        "primary" => pick(lang, "ძირითადი", "Primary"),
        "secondary" => pick(lang, "მეორადი", "Secondary"),
        _ => pick(lang, "დეტალი", "Detail"),
    }
}

pub fn scale_ref_name(lang: Lang, k: &str) -> &'static str {
    match k {
        "truck" => pick(lang, "სატვირთო (8მ)", "Truck (8m)"),
        "human" => pick(lang, "ადამიანი (1.8მ)", "Human (1.8m)"),
        "bus" => pick(lang, "ავტობუსი (12მ)", "Bus (12m)"),
        _ => pick(lang, "მანქანა (4.5მ)", "Car (4.5m)"),
    }
}

pub fn flow_kind_name(lang: Lang, k: &str) -> &'static str {
    match k {
        "flank" => pick(lang, "ფლანგი", "Flank"),
        "shortcut" => pick(lang, "მოკლე გზა", "Shortcut"),
        "jump" => pick(lang, "ნახტომი", "Jump"),
        "sightline" => pick(lang, "ხედვის ხაზი", "Sightline"),
        _ => pick(lang, "მთავარი მარშრუტი", "Main Route"),
    }
}

pub fn weapon_name(lang: Lang, w: &str) -> &'static str {
    match w {
        "homing" => pick(lang, "თვითდამიზნებადი", "Homing Rockets"),
        "napalm" => pick(lang, "ნაპალმი", "Napalm"),
        "mg" => pick(lang, "ტყვიამფრქვევი", "Power MG"),
        "freeze" => pick(lang, "გამყინავი", "Freeze Blast"),
        "ricochet" => pick(lang, "რიკოშეტი", "Ricochet"),
        "lightning" => pick(lang, "ელვა", "Lightning"),
        _ => pick(lang, "რაკეტები", "Fire Missiles"),
    }
}

pub fn arena_shape_name(lang: Lang, s: &str) -> &'static str {
    match s {
        "circle" => pick(lang, "წრიული", "Circular"),
        "rect" => pick(lang, "მართკუთხა", "Rectangular"),
        _ => pick(lang, "რვაკუთხედი", "Octagon"),
    }
}

pub fn arena_mat_name(lang: Lang, m: &str) -> &'static str {
    match m {
        "asphalt" => pick(lang, "ასფალტი", "Asphalt"),
        "metal" => pick(lang, "ფოლადი", "Steel"),
        "sand" => pick(lang, "ქვიშა", "Sand"),
        "earth" => pick(lang, "მიწა", "Dirt"),
        _ => pick(lang, "ბეტონი", "Concrete"),
    }
}

pub fn block_shape_name(lang: Lang, s: &str) -> &'static str {
    match s {
        "cyl" => pick(lang, "ცილინდრი", "Cylinder"),
        "cone" => pick(lang, "კონუსი", "Cone"),
        "dome" => pick(lang, "გუმბათი", "Dome"),
        "cap" => pick(lang, "კაფსულა", "Cap"),
        "ramp" => pick(lang, "პანდუსი", "Ramp"),
        _ => pick(lang, "კუბი", "Box"),
    }
}

pub fn rock_form_name(lang: Lang, f: &str) -> &'static str {
    match f {
        "slab" => pick(lang, "ფიქალი", "Slab"),
        "spire" => pick(lang, "შპილი", "Spire"),
        "pile" => pick(lang, "გროვა", "Pile"),
        "pillars" => pick(lang, "სვეტები", "Columns"),
        "arch" => pick(lang, "თაღი", "Arch"),
        "pebbles" => pick(lang, "კენჭები", "Pebbles"),
        "mix" => pick(lang, "შერეული", "Mixed"),
        _ => pick(lang, "ლოდი", "Boulder"),
    }
}

pub fn rock_tone_name(lang: Lang, t: &str) -> &'static str {
    match t {
        "sand" => pick(lang, "ქვიშა", "Sand"),
        "dark" => pick(lang, "მუქი", "Dark"),
        "red" => pick(lang, "წითელი", "Red"),
        "moss" => pick(lang, "ხავსი", "Mossy"),
        _ => pick(lang, "ნაცრისფერი", "Grey"),
    }
}

pub fn tool_name<'a>(lang: Lang, id: &'a str) -> &'a str {
    match id {
        "sel" => pick(lang, "მონიშვნა", "Select & Move"),
        "erase" => pick(lang, "საშლელი", "Eraser"),
        "rule" => pick(lang, "სახაზავი", "Ruler"),
        "note" => pick(lang, "წარწერა", "Note"),
        "group" => pick(lang, "ფერენტ ჯგუფი", "Parent Group"),
        "pen" => pick(lang, "გზის ხატვა", "Draw Road"),
        "ang" => pick(lang, "გზა ზუსტი კუთხით", "Angled Road"),
        "arc" => pick(lang, "გზა მომრგვალებული კუთხით", "Rounded Road"),
        "plr" => pick(lang, "მართკუთხა მოედანი", "Rectangular Plaza"),
        "plo" => pick(lang, "ოვალური მოედანი", "Oval Plaza"),
        "fence" => pick(lang, "ღობე", "Fence"),
        "wfall" => pick(lang, "მდინარის ჩანჩქერი", "River Fall"),
        "arena" => pick(lang, "არენის ბაქანი", "Arena Floor"),
        "wall" => pick(lang, "არენის კედელი", "Arena Wall"),
        "field" => pick(lang, "მინდორი", "Field"),
        "verge" => pick(lang, "მინდორი გვერდზე", "Roadside Verge"),
        "ring" => pick(lang, "წრე", "Ring Road"),
        "join" => pick(lang, "შეერთება", "Join Roads"),
        "wid" => pick(lang, "გზის სიგანე", "Road Width"),
        "wet" => pick(lang, "სველი გზა", "Wet Road"),
        "ice" => pick(lang, "გაყინული გზა", "Frozen Road"),
        "block" => pick(lang, "გადაკეტილი გზა", "Roadblock"),
        "mount" => pick(lang, "მთა", "Mountain"),
        "rock" => pick(lang, "კლდე / ლოდი", "Rock / Cliff"),
        "bldg" => pick(lang, "შენობა", "Building"),
        "bunker" => pick(lang, "ბუნკერი / ნანგრევი", "Bunker / Ruin"),
        "pine" => pick(lang, "ხეები (ფუნჯი)", "Trees (Brush)"),
        "river" => pick(lang, "მდინარე", "River"),
        "pool" => pick(lang, "სითხის აუზი", "Liquid Pool"),
        "rock_brush" => pick(lang, "ქვები (ფუნჯი)", "Stones (Brush)"),
        "waterfall" => pick(lang, "ჩანჩქერი", "Waterfall"),
        "cave" => pick(lang, "გამოქვაბული", "Cave"),
        "mineshaft" => pick(lang, "მაღარო", "Mine Shaft"),
        "rail" => pick(lang, "ლიანდაგები", "Railway Tracks"),
        "train" => pick(lang, "მატარებელი", "Train"),
        "vfx_rain" => pick(lang, "წვიმა (VFX)", "Rain (VFX)"),
        "vfx_snow" => pick(lang, "თოვლი (VFX)", "Snow (VFX)"),
        "vfx_lightning" => pick(lang, "ელვა (VFX)", "Lightning (VFX)"),
        "vfx_storm" => pick(lang, "ქარიშხალი (VFX)", "Storm (VFX)"),
        "vfx_tornado" => pick(lang, "ტორნადო (VFX)", "Tornado (VFX)"),
        "zone" => pick(lang, "ბიომის ზონა", "District Zone"),
        "prompt_pin" => pick(lang, "პრომპტ-პინი", "AI Prompt Pin"),
        "cam_pin" => pick(lang, "კამერის ხედი", "Camera View"),
        "scale_ref" => pick(lang, "მასშტაბის ეტალონი", "Scale Ref"),
        "flow_arrow" => pick(lang, "ნაკადის ისარი", "Flow Arrow"),
        "grandstand" => pick(lang, "ტრიბუნა", "Grandstand"),
        "gate" => pick(lang, "კარიბჭე", "Blast Gate"),
        "lighttower" => pick(lang, "პროჟექტორი", "Floodlight"),
        "fueltank" => pick(lang, "ცისტერნა", "Fuel Tank"),
        "container" => pick(lang, "კონტეინერი", "Container"),
        "crane" => pick(lang, "ამწე", "Crane"),
        "helipad" => pick(lang, "ვერტმფრენის ბაქანი", "Helipad"),
        "garage" => pick(lang, "გარაჟი / ბოქსი", "Repair Garage"),
        "safezone" => pick(lang, "უსაფრთხო ზონა", "Safe Zone"),
        "deathzone" => pick(lang, "სიკვდილის ზონა", "Kill / Bounds"),
        "blockout" => pick(lang, "უნიკალური ბლოკი", "Blockout Mesh"),
        "start" => pick(lang, "სტარტი", "Start Gate"),
        "finish" => pick(lang, "ფინიში", "Finish Gate"),
        "spawn" => pick(lang, "მანქანის სპაუნი", "Vehicle Spawn"),
        "sprace" => pick(lang, "სპაუნი: რბოლა", "Spawn: Race"),
        "sparena" => pick(lang, "სპაუნი: არენა", "Spawn: Arena"),
        "spworld" => pick(lang, "სპაუნი: სამყარო", "Spawn: Open World"),
        "spchal" => pick(lang, "სპაუნი: ჩელენჯი", "Spawn: Challenge"),
        "boss" => pick(lang, "ბოსი / ივენთი", "Boss / Event"),
        "weapon" => pick(lang, "იარაღის პიკაპი", "Weapon Pickup"),
        "heal" => pick(lang, "რემონტი / სიცოცხლე", "Repair / Health"),
        "shield" => pick(lang, "ფარი / ჯავშანი", "Armor Shield"),
        "portal" => pick(lang, "პორტალი", "Portal Gate"),
        "jpad" => pick(lang, "ბატუტი", "Jump Pad"),
        "rtrap" => pick(lang, "რანდომ ტრეპი", "Random Trap"),
        "rtrap_brush" => pick(lang, "რანდომ მიმოფანტვა", "Scatter Traps"),
        "saw" => pick(lang, "ხერხი", "Sawblade"),
        "laser" => pick(lang, "ლაზერები", "Lasers"),
        "thorns" => pick(lang, "ეკლები", "Spikes"),
        "cata" => pick(lang, "კატაპულტა", "Catapult"),
        "ball" => pick(lang, "ბურთის გზა", "Ball Spawner/Ender"),
        "turnl" => pick(lang, "მოხვევა მარცხნივ", "Turn Sign Left"),
        "turnr" => pick(lang, "მოხვევა მარჯვნივ", "Turn Sign Right"),
        "mine" => pick(lang, "ნაღმი", "Landmine"),
        "flame" => pick(lang, "ცეცხლის ჭავლი", "Flame Jet"),
        "crusher" => pick(lang, "პრესი / ქრაშერი", "Crusher Press"),
        "hazard" => pick(lang, "მჟავა / ლავა", "Acid / Lava Pit"),
        "easter" => pick(lang, "ისტერ ეგი", "Easter Egg"),
        "secretwall" => pick(lang, "საიდუმლო კედელი", "Secret Wall"),
        "switch" => pick(lang, "ჩამრთველი", "Switch / Trigger"),
        "up" => pick(lang, "აღმართი", "Uphill"),
        "down" => pick(lang, "დაღმართი", "Downhill"),
        "gap" => pick(lang, "გადასახტომი", "Jump Gap"),
        "drop" => pick(lang, "ჩასავარდნი", "Drop-off"),
        "dip" => pick(lang, "ჩაღრმავება", "Dip"),
        "hump" => pick(lang, "აწეული მიწა", "Hump"),
        "kick" => pick(lang, "ტრამპლინი", "Ramp Kicker"),
        "tl" => pick(lang, "გადახრა მარცხნივ", "Bank Left"),
        "tr" => pick(lang, "გადახრა მარჯვნივ", "Bank Right"),
        "brw" => pick(lang, "ხის ხიდი", "Wood Bridge"),
        "brl" => pick(lang, "გრძელი ხიდი", "Long Bridge"),
        "brs" => pick(lang, "ქვის ხიდი", "Stone Bridge"),
        "tun" => pick(lang, "გვირაბი", "Tunnel"),
        "blue" => pick(lang, "ლურჯი ბოთლი", "Blue Bottle"),
        "orange" => pick(lang, "ნარინჯ. ბოთლი", "Orange Bottle"),
        "box" => pick(lang, "კითხვის ყუთი", "Mystery Box"),
        "turbo" => pick(lang, "ტურბო ბუსტი", "Turbo Boost"),
        "ghump" => pick(lang, "აწეული მიწა", "Raised Terrain"),
        "gdip" => pick(lang, "ჩაღრმავებული მიწა", "Terrain Dip"),
        _ => id,
    }
}

pub fn preset_cards(lang: Lang) -> Vec<(&'static str, &'static str, &'static str, &'static str)> {
    if lang.is_ka() {
        vec![
            ("coliseum", "არენა", "საბრძოლო კოლიზეუმი", "რვაკუთხა საბრძოლო არენა ზედა რგოლით, ლავის ორმოთი, პორტალებით, 8 სპაუნით, მთებით და საიდუმლო ისტერ ეგით."),
            ("rooftop", "არენა", "სახურავების ბრძოლა", "4 ცათამბჯენის ბაქანი ფოლადის ხიდებით, ბატუტებით, პორტალებით, დანგრევადი კოშკებით და ბოსით."),
            ("wasteland", "არენა", "კანიონის დანგრევა", "მთებით შემოსაზღვრული კანიონი მჟავის ორმოთი, ბუნკერებით, ტრეპებით და გაბზარული საიდუმლო კედლით."),
            ("derby", "ჰიბრიდი", "რვიანი დერბი", "ჰიბრიდული რბოლა + ბრძოლა რვიან ტრასაზე ცენტრალური ქრაშერით და იარაღებით."),
            ("cyberlands", "რბოლა", "CyberLands ტრასა", "მრავალდონიანი სარბოლო ტრასა ხიდებით, ტრამპლინებით, სიმაღლეებით და მოკლე გზებით."),
            ("blank_arena", "ცარიელი", "ცარიელი რუკა", "აირჩიე ზომა, ტიპი და გარემო და დაიწყე სუფთა ფურცლიდან."),
        ]
    } else {
        vec![
            ("coliseum", "ARENA", "Battle Coliseum", "Octagonal walled battle bowl with elevated ring highway, central lava+crusher pit, paired portals, 8 spawns, mountains & secret vault."),
            ("rooftop", "ARENA", "Skyline Rooftops", "4 high-rise rooftop battle platforms linked by steel skybridges, jump pads, portals, destructible towers & gunship boss."),
            ("wasteland", "ARENA", "Demolition Wasteland", "Mountain-ringed canyon bowl with acid pit, concrete bunkers, random trap minefield, boss arena & secret wall."),
            ("derby", "HYBRID", "Figure-8 Derby", "Hybrid racing + vehicular combat figure-8 with central crusher crossroads, weapons, random traps & grandstands."),
            ("cyberlands", "RACING", "CyberLands Circuit", "Multi-level racing track with bridges, jumps, elevation profiles & alternate shortcuts."),
            ("blank_arena", "BLANK", "Blank Map", "Choose size, type and environment and start from a clean sheet."),
        ]
    }
}

pub fn help_items(lang: Lang) -> Vec<(&'static str, &'static str)> {
    if lang.is_ka() {
        vec![
            ("პროექტები", "ყოველ რუკას თავისი ჩანართი აქვს. Ctrl+T: ახალი ჩანართი, Ctrl+N: ახალი რუკა, Ctrl+S: შენახვა, Ctrl+W: დახურვა."),
            ("ხედის მართვა", "Shift+LMB / MMB / RMB: 3D ორბიტა · Space+LMB: გაწევა · ბორბალი: ზუმი · RMB+WASD/EQ: ფრენა · V: 2D/3D · F5: ოთხი ხედი."),
            ("ტრანსფორმაცია", "Q/W/E/S: კომბინირებული / გაწევა / ტრიალი / ზომა · G (ან XG/YG/ZG): კურსორით გადატანა · R: +45° · L: სამყარო/ლოკალური."),
            ("იერარქია", "Ctrl+G: ფერენტ ჯგუფი · Ctrl+P: ფერენტზე მიბმა · Ctrl+H: დამალვა · Ctrl+L: ჩაკეტვა · Ctrl+D: დუბლირება."),
            ("გზის წერტილები", "Tab: წერტილების რედაქტირება · M: შეერთება · U: გახსნა · C: ჩაჭრა · Shift+C: სიგრძეზე გაჭრა · ქვედა პროფილში ისრებით Z და გვერდზე გაწევა."),
            ("კამერები და MCP", "Shift+C: კამერა ამ ხედიდან · [ / ]: კამერებზე გადართვა · Ctrl+,: პარამეტრები, კლავიშები და Claude/Codex/Antigravity MCP."),
        ]
    } else {
        vec![
            ("Projects", "Each map has its own tab. Ctrl+T: new tab, Ctrl+N: new map dialog, Ctrl+S: save, Ctrl+W: close."),
            ("Viewport Camera", "Shift+LMB / MMB / RMB: 3D orbit · Space+LMB: pan · Wheel: zoom · RMB+WASD/EQ: fly · V: 2D/3D · F5: 4-pane Quad View."),
            ("Transform Gizmos", "Q/W/E/S: Universal / Move / Rotate / Scale · G (or XG/YG/ZG): modal grab · R: +45° · L: World/Local space."),
            ("Hierarchy", "Ctrl+G: group into Parent · Ctrl+P: parent selected · Ctrl+H: hide · Ctrl+L: lock · Ctrl+D: duplicate."),
            ("Road Points", "Tab: road point edit · M: merge · U: unmerge · C: cut · Shift+C: cut lengthwise · Elevation strip: Blue Z & Red tangent arrows."),
            ("Cameras & MCP", "Shift+C: save camera · [ / ]: cycle cameras · Ctrl+,: Settings, customizable Keys & Claude/Codex/Antigravity live MCP."),
        ]
    }
}

pub fn default_hint(lang: Lang) -> &'static str {
    pick(
        lang,
        "Shift+მარცხენა ან შუა ღილაკი: ტრიალი · Space+მარცხენა: გაწევა · ბორბალი: ზუმი · მარჯვენა+WASD: ფრენა · F: ფოკუსი · Shift+A: დამატება",
        "Shift+Left or middle button: orbit · Space+Left: pan · Wheel: zoom to cursor · Right button+WASD: fly · F: zoom to selection · Shift+A: add",
    )
}
