//! Sofia fork custom gameplay, gunplay, stealth, AI, audio, and performance settings.
use super::*;

/// Register custom gameplay tweaks (cell respawn hours + enemy spawn/HP/damage multipliers)
/// in the Pause Menu → Settings → Gameplay → Combat and `NVForever.ini`.
pub(super) fn register_custom_gameplay_tweaks(app: &mut App) {
    const RESPAWN_CHOICES: &[(&str, Option<f32>)] = &[
        ("Default", None),
        ("1h", Some(1.0)),
        ("2h", Some(2.0)),
        ("6h", Some(6.0)),
        ("12h", Some(12.0)),
        ("24h", Some(24.0)),
        ("48h", Some(48.0)),
        ("72h", Some(72.0)),
    ];
    add_choice_list(
        app,
        Setting {
            key: "cell-respawn-hours",
            group: GROUP_WORLD,
            label: "Cell respawn hours",
            note: "In-game hours away before cleared cells and respawning enemies reset. Default uses the game/plugin value (72h).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| RESPAWN_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::cell_respawn_hours();
                RESPAWN_CHOICES
                    .iter()
                    .find(|(_, v)| *v == cur)
                    .map(|(n, _)| (*n).to_string())
                    .unwrap_or_else(|| "Default".to_string())
            },
            pick: |_, name| {
                let val = RESPAWN_CHOICES
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(name.trim()))
                    .map(|(_, v)| *v)
                    .unwrap_or_else(|| name.trim().trim_end_matches('h').parse::<f32>().ok().filter(|&h| h > 0.0));
                fnv_sim::custom_tweaks::set_cell_respawn_hours(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::cell_respawn_hours();
                RESPAWN_CHOICES
                    .iter()
                    .find(|(_, v)| *v == cur)
                    .map(|(n, _)| (*n).to_string())
                    .unwrap_or_else(|| "Default".to_string())
            },
            load: |_, name| {
                let val = RESPAWN_CHOICES
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(name.trim()))
                    .map(|(_, v)| *v)
                    .unwrap_or_else(|| name.trim().trim_end_matches('h').parse::<f32>().ok().filter(|&h| h > 0.0));
                fnv_sim::custom_tweaks::set_cell_respawn_hours(val);
                true
            },
            ask_keep: false,
        },
    );

    add_choice_list(
        app,
        Setting {
            key: "shop-restock-hours",
            group: GROUP_WORLD,
            label: "Shop restock hours",
            note: "In-game hours between merchant stock and caps resets. Default uses the vanilla Wed/Sun midnight schedule.",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| RESPAWN_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::shop_restock_hours();
                RESPAWN_CHOICES
                    .iter()
                    .find(|(_, v)| *v == cur)
                    .map(|(n, _)| (*n).to_string())
                    .unwrap_or_else(|| "Default".to_string())
            },
            pick: |_, name| {
                let val = RESPAWN_CHOICES
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(name.trim()))
                    .map(|(_, v)| *v)
                    .unwrap_or_else(|| name.trim().trim_end_matches('h').parse::<f32>().ok().filter(|&h| h > 0.0));
                fnv_sim::custom_tweaks::set_shop_restock_hours(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::shop_restock_hours();
                RESPAWN_CHOICES
                    .iter()
                    .find(|(_, v)| *v == cur)
                    .map(|(n, _)| (*n).to_string())
                    .unwrap_or_else(|| "Default".to_string())
            },
            load: |_, name| {
                let val = RESPAWN_CHOICES
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(name.trim()))
                    .map(|(_, v)| *v)
                    .unwrap_or_else(|| name.trim().trim_end_matches('h').parse::<f32>().ok().filter(|&h| h > 0.0));
                fnv_sim::custom_tweaks::set_shop_restock_hours(val);
                true
            },
            ask_keep: false,
        },
    );

    const CAPS_CHOICES: &[(&str, u32)] = &[("1x", 1), ("2x", 2), ("3x", 3), ("5x", 5), ("10x", 10)];
    add_choice_list(
        app,
        Setting {
            key: "shop-caps-mult",
            group: GROUP_WORLD,
            label: "Store caps multiplier",
            note: "Multiplies merchant caps (Caps001) whenever shop stock restocks (1x = vanilla).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| CAPS_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| format!("{}x", fnv_sim::custom_tweaks::shop_caps_mult()),
            pick: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<u32>().unwrap_or(1);
                fnv_sim::custom_tweaks::set_shop_caps_mult(val);
                true
            },
            save: |_| format!("{}x", fnv_sim::custom_tweaks::shop_caps_mult()),
            load: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<u32>().unwrap_or(1);
                fnv_sim::custom_tweaks::set_shop_caps_mult(val);
                true
            },
            ask_keep: false,
        },
    );

    add_choice_list(
        app,
        Setting {
            key: "shop-stock-mult",
            group: GROUP_WORLD,
            label: "Store stock multiplier",
            note: "Multiplies merchant item stock quantities (excluding caps) whenever shop stock restocks (1x = vanilla).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| CAPS_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| format!("{}x", fnv_sim::custom_tweaks::shop_stock_mult()),
            pick: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<u32>().unwrap_or(1);
                fnv_sim::custom_tweaks::set_shop_stock_mult(val);
                true
            },
            save: |_| format!("{}x", fnv_sim::custom_tweaks::shop_stock_mult()),
            load: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<u32>().unwrap_or(1);
                fnv_sim::custom_tweaks::set_shop_stock_mult(val);
                true
            },
            ask_keep: false,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-trash-auto-sell",
            group: GROUP_WORLD,
            label: "Mark & auto-sell trash",
            note: "On: Middle Click or Ctrl+Left Click in the Pip-Boy marks items as [TRASH] and auto-sells them when opening a vendor (only up to the vendor's available caps).",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::trash_auto_sell(),
            set: |_, on| fnv_sim::custom_tweaks::set_trash_auto_sell(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-auto-loot",
            group: GROUP_WORLD,
            label: "Mark & auto-loot items",
            note: "On: Press L in the Pip-Boy (or container) to mark items as [AUTO] and auto-loot them when opening containers or corpses (skips stealing).",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::auto_loot(),
            set: |_, on| fnv_sim::custom_tweaks::set_auto_loot(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-auto-buy",
            group: GROUP_WORLD,
            label: "Mark & auto-buy items",
            note: "On: Press K in the Pip-Boy, container, or vendor menu to mark items as [BUY] and auto-buy them when opening a vendor (up to your available caps).",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::auto_buy(),
            set: |_, on| fnv_sim::custom_tweaks::set_auto_buy(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-auto-repair",
            group: GROUP_WORLD,
            label: "Mark & auto-repair items",
            note: "On: Press H in the Pip-Boy to mark items as [REPAIR] and auto-repair them when opening a repair vendor's menu (up to your available caps).",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::auto_repair(),
            set: |_, on| fnv_sim::custom_tweaks::set_auto_repair(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-retroactive-explorer",
            group: GROUP_WORLD,
            label: "Retroactive Explorer perk",
            note: "On: Having the Explorer perk dynamically reveals all map markers (including new landmarks added by mods after picking the perk, without granting free fast travel).",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::retroactive_explorer(),
            set: |_, on| fnv_sim::custom_tweaks::set_retroactive_explorer(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "all-cells-reset",
            group: GROUP_WORLD,
            label: "All cells reset",
            note: "On: ignores Encounter Zone 'Never Resets' flags and brings back dead generic actors after Cell respawn hours (never quest, persistent, merchant, or unique named NPCs).",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::all_cells_reset(),
            set: |_, on| fnv_sim::custom_tweaks::set_all_cells_reset(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "respawn-quest-npcs",
            group: GROUP_WORLD,
            label: "Respawn quest & named NPCs",
            note: "On: dead quest, essential, persistent, merchant, and unique named NPCs also come back on cell reset (for fun; may break quests).",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::respawn_quest_npcs(),
            set: |_, on| fnv_sim::custom_tweaks::set_respawn_quest_npcs(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "kill-rival-rep",
            group: GROUP_WORLD,
            label: "Kill rivals for reputation",
            note: "On: killing a faction's member gives fame with the reputations of that faction's enemies (data-driven from FACT relations: New Vegas and TTW).",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::kill_rival_rep(),
            set: |_, on| fnv_sim::custom_tweaks::set_kill_rival_rep(on),
            slider: None,
        },
    );

    const RIVAL_FAME_CHOICES: &[(&str, f32)] = &[
        ("0.5 (Default)", 0.5),
        ("1.0", 1.0),
        ("2.0", 2.0),
        ("3.0", 3.0),
        ("5.0", 5.0),
        ("10.0", 10.0),
    ];
    add_choice_list(
        app,
        Setting {
            key: "kill-rival-rep-amount",
            group: GROUP_WORLD,
            label: "Rival kill fame amount",
            note: "Fame gained per rival faction kill when 'Kill rivals for reputation' is on (default 0.5).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| RIVAL_FAME_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::kill_rival_rep_amount() as f32;
                RIVAL_FAME_CHOICES
                    .iter()
                    .find(|(_, v)| (*v - cur).abs() < 0.01)
                    .map(|(n, _)| (*n).to_string())
                    .unwrap_or_else(|| format!("{cur:.1}"))
            },
            pick: |_, name| {
                let val = name.split_whitespace().next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(1.0);
                fnv_sim::custom_tweaks::set_kill_rival_rep_amount(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::kill_rival_rep_amount() as f32;
                RIVAL_FAME_CHOICES
                    .iter()
                    .find(|(_, v)| (*v - cur).abs() < 0.01)
                    .map(|(n, _)| (*n).to_string())
                    .unwrap_or_else(|| format!("{cur:.1}"))
            },
            load: |_, name| {
                let val = name.split_whitespace().next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(0.5);
                fnv_sim::custom_tweaks::set_kill_rival_rep_amount(val);
                true
            },
            ask_keep: false,
        },
    );

    add_setting(
        app,
        Setting {
            key: "all-loot-respawns",
            group: GROUP_WORLD,
            label: "All world loot respawns",
            note: "On: when a cell resets, all non-merchant containers and picked-up loose world items respawn (warning: also resets non-respawning storage containers!).",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::all_loot_respawns(),
            set: |_, on| fnv_sim::custom_tweaks::set_all_loot_respawns(on),
            slider: None,
        },
    );

    const SPAWN_CHOICES: &[(&str, u32)] = &[("1x", 1), ("2x", 2), ("3x", 3), ("4x", 4), ("5x", 5)];
    add_choice_list(
        app,
        Setting {
            key: "enemy-spawn-mult",
            group: GROUP_WORLD,
            label: "Enemy spawn multiplier",
            note: "Multiplies living respawning enemies when entering or resetting a cell (1x = vanilla).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| SPAWN_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| format!("{}x", fnv_sim::custom_tweaks::enemy_spawn_mult()),
            pick: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<u32>().unwrap_or(1);
                fnv_sim::custom_tweaks::set_enemy_spawn_mult(val);
                true
            },
            save: |_| format!("{}x", fnv_sim::custom_tweaks::enemy_spawn_mult()),
            load: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<u32>().unwrap_or(1);
                fnv_sim::custom_tweaks::set_enemy_spawn_mult(val);
                true
            },
            ask_keep: false,
        },
    );

    const SPAWN_CAP_CHOICES: &[(&str, u32)] = &[("10", 10), ("20", 20), ("35", 35), ("50", 50), ("Unlimited", 0)];
    add_choice_list(
        app,
        Setting {
            key: "enemy-spawn-cap",
            group: GROUP_WORLD,
            label: "Enemy spawn cap / cell",
            note: "Maximum extra enemy clones added per cell by Enemy spawn multiplier (prevents slideshows in dense cells).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| SPAWN_CAP_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::enemy_spawn_cap();
                SPAWN_CAP_CHOICES
                    .iter()
                    .find(|(_, v)| *v == cur)
                    .map(|(n, _)| (*n).to_string())
                    .unwrap_or_else(|| if cur == 0 { "Unlimited".to_string() } else { cur.to_string() })
            },
            pick: |_, name| {
                let val = SPAWN_CAP_CHOICES
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(name.trim()))
                    .map(|(_, v)| *v)
                    .unwrap_or_else(|| name.trim().parse::<u32>().unwrap_or(20));
                fnv_sim::custom_tweaks::set_enemy_spawn_cap(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::enemy_spawn_cap();
                if cur == 0 { "Unlimited".to_string() } else { cur.to_string() }
            },
            load: |_, name| {
                let val = SPAWN_CAP_CHOICES
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(name.trim()))
                    .map(|(_, v)| *v)
                    .unwrap_or_else(|| name.trim().parse::<u32>().unwrap_or(20));
                fnv_sim::custom_tweaks::set_enemy_spawn_cap(val);
                true
            },
            ask_keep: false,
        },
    );

    const STAT_CHOICES: &[(&str, f32)] = &[
        ("0.5x", 0.5),
        ("1x", 1.0),
        ("1.5x", 1.5),
        ("2x", 2.0),
        ("3x", 3.0),
        ("4x", 4.0),
        ("5x", 5.0),
    ];
    add_choice_list(
        app,
        Setting {
            key: "enemy-hp-mult",
            group: GROUP_WORLD,
            label: "Enemy HP multiplier",
            note: "Scales non-player actor maximum health (1x = vanilla).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| STAT_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::enemy_hp_mult() as f32;
                STAT_CHOICES
                    .iter()
                    .find(|(_, v)| (*v - cur).abs() < 0.01)
                    .map(|(n, _)| (*n).to_string())
                    .unwrap_or_else(|| format!("{cur}x"))
            },
            pick: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<f32>().unwrap_or(1.0);
                fnv_sim::custom_tweaks::set_enemy_hp_mult(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::enemy_hp_mult() as f32;
                STAT_CHOICES
                    .iter()
                    .find(|(_, v)| (*v - cur).abs() < 0.01)
                    .map(|(n, _)| (*n).to_string())
                    .unwrap_or_else(|| format!("{cur}x"))
            },
            load: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<f32>().unwrap_or(1.0);
                fnv_sim::custom_tweaks::set_enemy_hp_mult(val);
                true
            },
            ask_keep: false,
        },
    );

    add_choice_list(
        app,
        Setting {
            key: "enemy-damage-mult",
            group: GROUP_WORLD,
            label: "Enemy damage multiplier",
            note: "Scales damage dealt to the player on top of difficulty (1x = vanilla).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| STAT_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::enemy_damage_mult() as f32;
                STAT_CHOICES
                    .iter()
                    .find(|(_, v)| (*v - cur).abs() < 0.01)
                    .map(|(n, _)| (*n).to_string())
                    .unwrap_or_else(|| format!("{cur}x"))
            },
            pick: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<f32>().unwrap_or(1.0);
                fnv_sim::custom_tweaks::set_enemy_damage_mult(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::enemy_damage_mult() as f32;
                STAT_CHOICES
                    .iter()
                    .find(|(_, v)| (*v - cur).abs() < 0.01)
                    .map(|(n, _)| (*n).to_string())
                    .unwrap_or_else(|| format!("{cur}x"))
            },
            load: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<f32>().unwrap_or(1.0);
                fnv_sim::custom_tweaks::set_enemy_damage_mult(val);
                true
            },
            ask_keep: false,
        },
    );

    add_choice_list(
        app,
        Setting {
            key: "headshot-damage-mult",
            group: GROUP_WORLD,
            label: "Headshot damage multiplier",
            note: "Scales headshot damage dealt to non-player actors on top of normal limb multipliers (1x = vanilla).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| STAT_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::headshot_damage_mult() as f32;
                STAT_CHOICES
                    .iter()
                    .find(|(_, v)| (*v - cur).abs() < 0.01)
                    .map(|(n, _)| (*n).to_string())
                    .unwrap_or_else(|| format!("{cur}x"))
            },
            pick: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<f32>().unwrap_or(1.0);
                fnv_sim::custom_tweaks::set_headshot_damage_mult(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::headshot_damage_mult() as f32;
                STAT_CHOICES
                    .iter()
                    .find(|(_, v)| (*v - cur).abs() < 0.01)
                    .map(|(n, _)| (*n).to_string())
                    .unwrap_or_else(|| format!("{cur}x"))
            },
            load: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<f32>().unwrap_or(1.0);
                fnv_sim::custom_tweaks::set_headshot_damage_mult(val);
                true
            },
            ask_keep: false,
        },
    );

    // Sofia AI Suite — Phase 1: Performance (Distance LOD, Think Budget, Sight Ray Budget)
    const LOD_CHOICES: &[(&str, u32)] = &[("Off", 0), ("Balanced", 1), ("Aggressive", 2)];
    const SIM_LOD_CHOICES: &[(&str, u32)] = &[("Off", 0), ("Balanced", 1), ("Aggressive", 2)];
    add_choice_list(
        app,
        Setting {
            key: "sofia-ai-lod",
            group: GROUP_WORLD,
            label: "Sofia AI: Distance LOD",
            note: "Throttles expensive tactical searches (cover, bounding, wall-step raycasts) for distant fighters while keeping animations and shooting smooth.",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| LOD_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::sofia_ai_lod();
                LOD_CHOICES.iter().find(|(_, v)| *v == cur).map(|(n, _)| (*n).to_string()).unwrap_or_else(|| "Balanced".to_string())
            },
            pick: |_, name| {
                let val = LOD_CHOICES.iter().find(|(n, _)| n.eq_ignore_ascii_case(name.trim())).map(|(_, v)| *v).unwrap_or(1);
                fnv_sim::custom_tweaks::set_sofia_ai_lod(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::sofia_ai_lod();
                LOD_CHOICES.iter().find(|(_, v)| *v == cur).map(|(n, _)| (*n).to_string()).unwrap_or_else(|| "Balanced".to_string())
            },
            load: |_, name| {
                let val = LOD_CHOICES.iter().find(|(n, _)| n.eq_ignore_ascii_case(name.trim())).map(|(_, v)| *v).unwrap_or(1);
                fnv_sim::custom_tweaks::set_sofia_ai_lod(val);
                true
            },
            ask_keep: false,
        },
    );

    const HYBRID_CPU_CHOICES: [(&str, &str); 4] = [
        ("Auto", "auto"),
        ("P-Cores", "p-cores"),
        ("All Cores", "all-cores"),
        ("Off", "off"),
    ];
    static HYBRID_CPU_INDEX: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    if let Some(saved) = stored_at_start(crate::cpu_placement::HYBRID_INI_KEY) {
        if let Some(i) = HYBRID_CPU_CHOICES.iter().position(|(n, k)| k.eq_ignore_ascii_case(saved.trim()) || n.eq_ignore_ascii_case(saved.trim())) {
            HYBRID_CPU_INDEX.store(i, std::sync::atomic::Ordering::Relaxed);
        }
    }
    add_choice_list(
        app,
        Setting {
            key: "hybrid-cpu-mode",
            group: GROUP_WORLD,
            label: "Hybrid CPU Mode",
            note: "P-core / E-core worker pool sizing on hybrid CPUs (restart required).",
            switches: "--hybrid-cpu-mode",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| HYBRID_CPU_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| HYBRID_CPU_CHOICES[HYBRID_CPU_INDEX.load(std::sync::atomic::Ordering::Relaxed).min(3)].0.to_string(),
            pick: |_, name| {
                let i = HYBRID_CPU_CHOICES.iter().position(|(n, k)| n.eq_ignore_ascii_case(name.trim()) || k.eq_ignore_ascii_case(name.trim())).unwrap_or(0);
                HYBRID_CPU_INDEX.store(i, std::sync::atomic::Ordering::Relaxed);
                true
            },
            save: |_| HYBRID_CPU_CHOICES[HYBRID_CPU_INDEX.load(std::sync::atomic::Ordering::Relaxed).min(3)].1.to_string(),
            load: |_, name| {
                let i = HYBRID_CPU_CHOICES.iter().position(|(n, k)| k.eq_ignore_ascii_case(name.trim()) || n.eq_ignore_ascii_case(name.trim())).unwrap_or(0);
                HYBRID_CPU_INDEX.store(i, std::sync::atomic::Ordering::Relaxed);
                true
            },
            ask_keep: false,
        },
    );

    nvf_play::settings::add_setting(
        app,
        Setting {
            key: "sofia-hrtf",
            group: "Sound",
            label: "Sofia: Headphone HRTF",
            note: "Binaural headphone spatialization (Woodworth ITD delay, far-ear head shadow, and front/back pinna cues) for 3D world sounds. Best on headphones; takes effect immediately.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::sofia_hrtf(),
            set: |_, on| fnv_sim::custom_tweaks::set_sofia_hrtf(on),
            slider: None,
        },
    );

    add_choice_list(
        app,
        Setting {
            key: "sofia-sim-lod",
            group: GROUP_WORLD,
            label: "Sofia: Simulation LOD",
            note: "Throttles distant clutter, gore, Foot IK and actor animation. Off disables the new simulation and animation throttling.",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| SIM_LOD_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::sofia_sim_lod();
                SIM_LOD_CHOICES.iter().find(|(_, v)| *v == cur).map(|(n, _)| (*n).to_string()).unwrap_or_else(|| "Balanced".to_string())
            },
            pick: |_, name| {
                let val = SIM_LOD_CHOICES.iter().find(|(n, _)| n.eq_ignore_ascii_case(name.trim())).map(|(_, v)| *v).unwrap_or(1);
                fnv_sim::custom_tweaks::set_sofia_sim_lod(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::sofia_sim_lod();
                SIM_LOD_CHOICES.iter().find(|(_, v)| *v == cur).map(|(n, _)| (*n).to_string()).unwrap_or_else(|| "Balanced".to_string())
            },
            load: |_, name| {
                let val = SIM_LOD_CHOICES.iter().find(|(n, _)| n.eq_ignore_ascii_case(name.trim())).map(|(_, v)| *v).unwrap_or(1);
                fnv_sim::custom_tweaks::set_sofia_sim_lod(val);
                true
            },
            ask_keep: false,
        },
    );

    const BUDGET_CHOICES: &[(&str, u32)] = &[("Unlimited", 0), ("8", 8), ("16", 16), ("32", 32)];
    add_choice_list(
        app,
        Setting {
            key: "sofia-ai-budget",
            group: GROUP_WORLD,
            label: "Sofia AI: Think budget / frame",
            note: "Caps expensive navmesh/raycast tactical searches per frame to prevent frame-time spikes in large firefights.",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| BUDGET_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::sofia_ai_budget() as u32;
                BUDGET_CHOICES.iter().find(|(_, v)| *v == cur).map(|(n, _)| (*n).to_string()).unwrap_or_else(|| "16".to_string())
            },
            pick: |_, name| {
                let val = BUDGET_CHOICES
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(name.trim()))
                    .map(|(_, v)| *v)
                    .unwrap_or_else(|| name.trim().parse::<u32>().unwrap_or(16));
                fnv_sim::custom_tweaks::set_sofia_ai_budget(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::sofia_ai_budget() as u32;
                BUDGET_CHOICES.iter().find(|(_, v)| *v == cur).map(|(n, _)| (*n).to_string()).unwrap_or_else(|| "16".to_string())
            },
            load: |_, name| {
                let val = BUDGET_CHOICES
                    .iter()
                    .find(|(n, _)| n.eq_ignore_ascii_case(name.trim()))
                    .map(|(_, v)| *v)
                    .unwrap_or_else(|| name.trim().parse::<u32>().unwrap_or(16));
                fnv_sim::custom_tweaks::set_sofia_ai_budget(val);
                true
            },
            ask_keep: false,
        },
    );

    const SIGHT_CHOICES: &[(&str, u32)] = &[("256", 256), ("512", 512), ("1024", 1024)];
    add_choice_list(
        app,
        Setting {
            key: "sofia-sight-budget",
            group: GROUP_WORLD,
            label: "Sofia AI: Sight ray budget",
            note: "Maximum line-of-sight physics raycasts per detection measurement round (lower saves CPU with high enemy multipliers).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| SIGHT_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| format!("{}", fnv_sim::custom_tweaks::sofia_sight_budget()),
            pick: |_, name| {
                let val = name.trim().parse::<u32>().unwrap_or(512);
                fnv_sim::custom_tweaks::set_sofia_sight_budget(val);
                true
            },
            save: |_| format!("{}", fnv_sim::custom_tweaks::sofia_sight_budget()),
            load: |_, name| {
                let val = name.trim().parse::<u32>().unwrap_or(512);
                fnv_sim::custom_tweaks::set_sofia_sight_budget(val);
                true
            },
            ask_keep: false,
        },
    );

    // Sofia AI Suite — Phase 2: Firefight Realism
    add_setting(
        app,
        Setting {
            key: "sofia-cover-reload",
            group: GROUP_WORLD,
            label: "Sofia AI: Tactical cover reload",
            note: "On: NPCs reload early (< 35% mag) while safely tucked behind cover or out of sight instead of peeking empty.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::sofia_cover_reload(),
            set: |_, on| fnv_sim::custom_tweaks::set_sofia_cover_reload(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-suppression",
            group: GROUP_WORLD,
            label: "Sofia AI: Bullet suppression & pinning",
            note: "On: incoming fire and hits build suppression that pins enemies in cover longer and widens their aim spread.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::sofia_suppression(),
            set: |_, on| fnv_sim::custom_tweaks::set_sofia_suppression(on),
            slider: None,
        },
    );

    // Sofia AI Suite — Phases 3-5: Unseen-Sniper Scatter, Sight-Occluded Flanking, Playstyle Adaptation
    add_setting(
        app,
        Setting {
            key: "sofia-sniper-scatter",
            group: GROUP_WORLD,
            label: "Sofia AI: Unseen-sniper scatter",
            note: "On: when an ally is dropped by a sneak or distant shot, nearby comrades avoid the corpse killzone and scramble into cover facing the estimated shot lane.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::sofia_sniper_scatter(),
            set: |_, on| fnv_sim::custom_tweaks::set_sofia_sniper_scatter(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-occluded-flank",
            group: GROUP_WORLD,
            label: "Sofia AI: Sight-occluded flanking",
            note: "On: flankers prefer flank spots and bowed approaches hidden from the player's line of sight.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::sofia_occluded_flank(),
            set: |_, on| fnv_sim::custom_tweaks::set_sofia_occluded_flank(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-playstyle-adapt",
            group: GROUP_WORLD,
            label: "Sofia AI: Adapt to player playstyle",
            note: "On: tracks whether you fight as a sniper, stealth, rusher, or explosives player — enemies spread wider vs snipers/explosives and kite backward vs rushers.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::sofia_playstyle_adapt(),
            set: |_, on| fnv_sim::custom_tweaks::set_sofia_playstyle_adapt(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-human-aim",
            group: GROUP_WORLD,
            label: "Sofia AI: Humanized marksmanship",
            note: "On: NPCs need 0.6s to settle aim after sprinting, lose tracking accuracy when you sprint laterally, and shoot worse in the dark unless your Pip-Boy light is on.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::sofia_human_aim(),
            set: |_, on| fnv_sim::custom_tweaks::set_sofia_human_aim(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-battle-echo",
            group: GROUP_WORLD,
            label: "Sofia AI: Gunfire echo & reinforcements",
            note: "On: unsilenced gunfire echoes down vaults/camps so nearby idle allies come investigate the battle, while silenced/suppressed shots stay completely quiet.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::sofia_battle_echo(),
            set: |_, on| fnv_sim::custom_tweaks::set_sofia_battle_echo(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-smart-launchers",
            group: GROUP_WORLD,
            label: "Sofia AI: Predictive launchers & ally safety",
            note: "On: NPCs with missile/grenade launchers lead moving targets, aim near feet for splash damage, and hold fire if a charging melee ally would run into the blast.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::sofia_smart_launchers(),
            set: |_, on| fnv_sim::custom_tweaks::set_sofia_smart_launchers(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-flush-grenades",
            group: GROUP_WORLD,
            label: "Sofia AI: Anti-camper flush grenades",
            note: "On: NPCs carrying grenades check ceiling headroom and lob a flush grenade when you camp behind cover out of sight for > 4s.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::sofia_flush_grenades(),
            set: |_, on| fnv_sim::custom_tweaks::set_sofia_flush_grenades(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-cover-prefire",
            group: GROUP_WORLD,
            label: "Sofia AI: Suppressive cover prefire",
            note: "On: gunners keep firing suppressive bursts at your last-seen cover edge for ~2.5s after you duck out of sight.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::sofia_cover_prefire(),
            set: |_, on| fnv_sim::custom_tweaks::set_sofia_cover_prefire(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-smart-retreat",
            group: GROUP_WORLD,
            label: "Sofia AI: Squad-cohesive retreat & last stand",
            note: "On: wounded enemies fall back toward living squadmates (70% away / 30% toward allies) and snap into a cornered Last Stand instead of cowering endlessly.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::sofia_smart_retreat(),
            set: |_, on| fnv_sim::custom_tweaks::set_sofia_smart_retreat(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-door-hold",
            group: GROUP_WORLD,
            label: "Sofia AI: Doorway hold for backup",
            note: "On: lone gunmen approaching a narrow doorway/chokepoint hold back briefly for nearby teammates (within 600 units) to stack up instead of trickling in one-by-one.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::sofia_door_hold(),
            set: |_, on| fnv_sim::custom_tweaks::set_sofia_door_hold(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-fireteam-roles",
            group: GROUP_WORLD,
            label: "Sofia AI: Fireteam Pin & Push",
            note: "On: automatic/rifle fighters extend suppressive cover prefire while shotgun/melee squadmates exploit the suppression window to push angles.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::sofia_fireteam_roles(),
            set: |_, on| fnv_sim::custom_tweaks::set_sofia_fireteam_roles(on),
            slider: None,
        },
    );

    const AI_SKILL_CHOICES: &[(&str, u32)] = &[
        ("Very Easy", 0),
        ("Easy", 1),
        ("Normal", 2),
        ("Hard", 3),
        ("Very Hard", 4),
    ];
    add_choice_list(
        app,
        Setting {
            key: "ai-skill-difficulty",
            group: GROUP_WORLD,
            label: "AI skill difficulty",
            note: "Very Easy-Very Hard scales NPC weapon skill for shot spread and melee attack chances, without changing damage.",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| AI_SKILL_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::ai_skill_difficulty();
                AI_SKILL_CHOICES.iter().find(|(_, v)| *v == cur).map(|(n, _)| (*n).to_string()).unwrap_or_else(|| "Normal".to_string())
            },
            pick: |_, name| {
                let val = AI_SKILL_CHOICES.iter().find(|(n, _)| n.eq_ignore_ascii_case(name.trim())).map(|(_, v)| *v).unwrap_or(2);
                fnv_sim::custom_tweaks::set_ai_skill_difficulty(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::ai_skill_difficulty();
                AI_SKILL_CHOICES.iter().find(|(_, v)| *v == cur).map(|(n, _)| (*n).to_string()).unwrap_or_else(|| "Normal".to_string())
            },
            load: |_, name| {
                let val = AI_SKILL_CHOICES.iter().find(|(n, _)| n.eq_ignore_ascii_case(name.trim())).map(|(_, v)| *v).unwrap_or(2);
                fnv_sim::custom_tweaks::set_ai_skill_difficulty(val);
                true
            },
            ask_keep: false,
        },
    );

    add_setting(
        app,
        Setting {
            key: "tactical-ai-approach",
            group: GROUP_WORLD,
            label: "Tactical enemy approach",
            note: "On: ranged fighters use spread-out flank approaches, including beyond weapon range.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::tactical_ai_approach(),
            set: |_, on| fnv_sim::custom_tweaks::set_tactical_ai_approach(on),
            slider: None,
        },
    );

    // Sofia Gameplay
    add_setting(
        app,
        Setting {
            key: "group-loot",
            group: GROUP_WORLD,
            label: "Group loot",
            note: "On: T opens one loot menu for corpses within Group loot range.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::group_loot(),
            set: |_, on| fnv_sim::custom_tweaks::set_group_loot(on),
            slider: None,
        },
    );

    const LOOT_RANGE_CHOICES: &[(&str, u32)] = &[("250", 250), ("500", 500), ("750", 750), ("1000", 1000)];
    add_choice_list(
        app,
        Setting {
            key: "group-loot-range",
            group: GROUP_WORLD,
            label: "Group loot range",
            note: "Radius in game units for Group loot corpse collection (default 500).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| LOOT_RANGE_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| format!("{}", fnv_sim::custom_tweaks::group_loot_range() as u32),
            pick: |_, name| {
                let val = name.trim().parse::<u32>().unwrap_or(500);
                fnv_sim::custom_tweaks::set_group_loot_range(val);
                true
            },
            save: |_| format!("{}", fnv_sim::custom_tweaks::group_loot_range() as u32),
            load: |_, name| {
                let val = name.trim().parse::<u32>().unwrap_or(500);
                fnv_sim::custom_tweaks::set_group_loot_range(val);
                true
            },
            ask_keep: false,
        },
    );

    add_setting(
        app,
        Setting {
            key: "bullet-time",
            group: GROUP_WORLD,
            label: "Bullet time",
            note: "On: hold the Bullet Time control (bindable in Controls) to slow world speed, spending AP per real second.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::bullet_time(),
            set: |_, on| fnv_sim::custom_tweaks::set_bullet_time(on),
            slider: None,
        },
    );

    const BT_SPEED_CHOICES: &[(&str, u32)] = &[("10%", 10), ("25%", 25), ("40%", 40), ("50%", 50)];
    add_choice_list(
        app,
        Setting {
            key: "bullet-time-speed",
            group: GROUP_WORLD,
            label: "Bullet time speed",
            note: "World time scale while Bullet time is active (default 25%).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| BT_SPEED_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| format!("{}%", fnv_sim::custom_tweaks::bullet_time_speed_pct()),
            pick: |_, name| {
                let val = name.trim().trim_end_matches('%').parse::<u32>().unwrap_or(25);
                fnv_sim::custom_tweaks::set_bullet_time_speed_pct(val);
                true
            },
            save: |_| format!("{}%", fnv_sim::custom_tweaks::bullet_time_speed_pct()),
            load: |_, name| {
                let val = name.trim().trim_end_matches('%').parse::<u32>().unwrap_or(25);
                fnv_sim::custom_tweaks::set_bullet_time_speed_pct(val);
                true
            },
            ask_keep: false,
        },
    );

    const BT_DRAIN_CHOICES: &[(&str, u32)] = &[("Free", 0), ("10 AP/s", 10), ("20 AP/s", 20), ("30 AP/s", 30), ("40 AP/s", 40)];
    add_choice_list(
        app,
        Setting {
            key: "bullet-time-drain",
            group: GROUP_WORLD,
            label: "Bullet time AP drain",
            note: "Action Points spent per real second while Bullet time is held (default 20 AP/s).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| BT_DRAIN_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::bullet_time_drain();
                if cur == 0 { "Free".to_string() } else { format!("{cur} AP/s") }
            },
            pick: |_, name| {
                let val = if name.trim().eq_ignore_ascii_case("Free") {
                    0
                } else {
                    name.trim().trim_end_matches(" AP/s").parse::<u32>().unwrap_or(20)
                };
                fnv_sim::custom_tweaks::set_bullet_time_drain(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::bullet_time_drain();
                if cur == 0 { "Free".to_string() } else { format!("{cur} AP/s") }
            },
            load: |_, name| {
                let val = if name.trim().eq_ignore_ascii_case("Free") {
                    0
                } else {
                    name.trim().trim_end_matches(" AP/s").parse::<u32>().unwrap_or(20)
                };
                fnv_sim::custom_tweaks::set_bullet_time_drain(val);
                true
            },
            ask_keep: false,
        },
    );

    const CROSSHAIR_SCALE_CHOICES: &[(&str, u32)] = &[
        ("50%", 50),
        ("75%", 75),
        ("100%", 100),
        ("125%", 125),
        ("150%", 150),
        ("175%", 175),
        ("200%", 200),
    ];
    add_choice_list(
        app,
        Setting {
            key: "crosshair-scale",
            group: GROUP_WORLD,
            label: "Dynamic crosshair scale",
            note: "Scales the dynamic crosshair size (50%-200%, default 100%).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| CROSSHAIR_SCALE_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::crosshair_scale();
                CROSSHAIR_SCALE_CHOICES.iter().find(|(_, v)| *v == cur).map(|(n, _)| *n).unwrap_or("100%").to_string()
            },
            pick: |_, name| {
                let val = CROSSHAIR_SCALE_CHOICES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v).unwrap_or(100);
                fnv_sim::custom_tweaks::set_crosshair_scale(val);
                true
            },
            save: |_| fnv_sim::custom_tweaks::crosshair_scale().to_string(),
            load: |_, s| {
                if let Ok(v) = s.trim().parse::<u32>() {
                    fnv_sim::custom_tweaks::set_crosshair_scale(v);
                    return true;
                }
                false
            },
            ask_keep: false,
        },
    );

    add_setting(
        app,
        Setting {
            key: "objective-markers",
            group: GROUP_WORLD,
            label: "Objective markers",
            note: "On: shows in-world markers over visible active-quest targets in the current place.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::objective_markers(),
            set: |_, on| fnv_sim::custom_tweaks::set_objective_markers(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "objective-marker-distance",
            group: GROUP_WORLD,
            label: "Objective marker distance",
            note: "On: displays your distance from each active-quest objective marker.",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::objective_marker_distance(),
            set: |_, on| fnv_sim::custom_tweaks::set_objective_marker_distance(on),
            slider: None,
        },
    );

    const OBJ_FADE_CHOICES: &[(&str, u32)] = &[
        ("Unlimited", 0),
        ("1500", 1500),
        ("3000", 3000),
        ("5000", 5000),
        ("8000", 8000),
        ("12000", 12000),
    ];
    add_choice_list(
        app,
        Setting {
            key: "objective-marker-fade",
            group: GROUP_WORLD,
            label: "Objective marker fade distance",
            note: "Max distance (in game units) before objective markers fade out (Unlimited = always visible).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| OBJ_FADE_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::objective_marker_fade();
                if cur == 0 { "Unlimited".to_string() } else { format!("{cur}") }
            },
            pick: |_, name| {
                let val = if name.trim().eq_ignore_ascii_case("Unlimited") {
                    0
                } else {
                    name.trim().parse::<u32>().unwrap_or(0)
                };
                fnv_sim::custom_tweaks::set_objective_marker_fade(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::objective_marker_fade();
                if cur == 0 { "Unlimited".to_string() } else { format!("{cur}") }
            },
            load: |_, name| {
                let val = if name.trim().eq_ignore_ascii_case("Unlimited") {
                    0
                } else {
                    name.trim().parse::<u32>().unwrap_or(0)
                };
                fnv_sim::custom_tweaks::set_objective_marker_fade(val);
                true
            },
            ask_keep: false,
        },
    );

    const HUMANOID_COMP_CHOICES: &[(&str, u32)] = &[
        ("1 (Vanilla)", 1),
        ("2", 2),
        ("3", 3),
        ("4", 4),
        ("6", 6),
        ("Unlimited", 0),
    ];
    add_choice_list(
        app,
        Setting {
            key: "max-humanoid-companions",
            group: GROUP_WORLD,
            label: "Max humanoid companions",
            note: "Maximum humanoid companions (Boone, Veronica, Cass, Arcade, Lily, Raul, etc.) allowed in your party at once.",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| HUMANOID_COMP_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::max_humanoid_companions();
                match cur {
                    0 => "Unlimited".to_string(),
                    1 => "1 (Vanilla)".to_string(),
                    n => format!("{n}"),
                }
            },
            pick: |_, name| {
                let val = if name.trim().eq_ignore_ascii_case("Unlimited") {
                    0
                } else {
                    name.trim().split_whitespace().next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(1)
                };
                fnv_sim::custom_tweaks::set_max_humanoid_companions(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::max_humanoid_companions();
                if cur == 0 { "Unlimited".to_string() } else { format!("{cur}") }
            },
            load: |_, name| {
                let val = if name.trim().eq_ignore_ascii_case("Unlimited") {
                    0
                } else {
                    name.trim().split_whitespace().next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(1)
                };
                fnv_sim::custom_tweaks::set_max_humanoid_companions(val);
                true
            },
            ask_keep: false,
        },
    );

    const PET_COMP_CHOICES: &[(&str, u32)] = &[
        ("1 (Vanilla)", 1),
        ("2", 2),
        ("Unlimited", 0),
    ];
    add_choice_list(
        app,
        Setting {
            key: "max-pet-companions",
            group: GROUP_WORLD,
            label: "Max pet companions",
            note: "Maximum non-humanoid/pet companions (ED-E, Rex, etc.) allowed in your party at once.",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| PET_COMP_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::max_pet_companions();
                match cur {
                    0 => "Unlimited".to_string(),
                    1 => "1 (Vanilla)".to_string(),
                    n => format!("{n}"),
                }
            },
            pick: |_, name| {
                let val = if name.trim().eq_ignore_ascii_case("Unlimited") {
                    0
                } else {
                    name.trim().split_whitespace().next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(1)
                };
                fnv_sim::custom_tweaks::set_max_pet_companions(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::custom_tweaks::max_pet_companions();
                if cur == 0 { "Unlimited".to_string() } else { format!("{cur}") }
            },
            load: |_, name| {
                let val = if name.trim().eq_ignore_ascii_case("Unlimited") {
                    0
                } else {
                    name.trim().split_whitespace().next().and_then(|s| s.parse::<u32>().ok()).unwrap_or(1)
                };
                fnv_sim::custom_tweaks::set_max_pet_companions(val);
                true
            },
            ask_keep: false,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-companion-revive",
            group: GROUP_WORLD,
            label: "Companion revive (Last Stand)",
            note: "On: instead of dying immediately, a living humanoid companion rushes to revive you (uses co-op Downed UI; press E to take over & revive; Game Over if companion dies).",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::companion_revive(),
            set: |_, on| fnv_sim::custom_tweaks::set_companion_revive(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-no-world-borders",
            group: GROUP_WORLD,
            label: "Walk past world borders (no invisible walls)",
            note: "On: lets the player walk through invisible world border walls and mountain barriers (NPCs still respect invisible walls).",
            switches: "",
            get: |_| fnv_sim::custom_tweaks::no_world_borders(),
            set: |_, on| fnv_sim::custom_tweaks::set_no_world_borders(on),
            slider: None,
        },
    );

    // ---- Realistic Gunplay (ballistics, spread/bloom, over-penetration) ----
    add_setting(
        app,
        Setting {
            key: "sofia-subtick-aim",
            group: GROUP_WORLD,
            label: "Sub-tick mouse aim",
            note: "On: compensates for half-frame mouse flick quantization when firing so fast flick shots land where you clicked instead of overshooting.",
            switches: "",
            get: |_| fnv_sim::realistic_gunplay::subtick_aim(),
            set: |_, on| fnv_sim::realistic_gunplay::set_subtick_aim(on),
            slider: None,
        },
    );

    const INPUT_BUFFER_CHOICES: &[(&str, u32)] = &[("Off", 0), ("80 ms", 80), ("120 ms", 120)];
    add_choice_list(
        app,
        Setting {
            key: "sofia-input-buffer",
            group: GROUP_WORLD,
            label: "Input buffering",
            note: "Buffers Jump, Reload, Fire, and Hotkeys (1-8) for 80ms or 120ms before an animation/cooldown ends so inputs execute on the first valid frame.",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| INPUT_BUFFER_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::sofia_input_buffer_ms();
                INPUT_BUFFER_CHOICES.iter().find(|(_, v)| *v == cur).map(|(n, _)| *n).unwrap_or("80 ms").to_string()
            },
            pick: |_, name| {
                let val = INPUT_BUFFER_CHOICES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v).unwrap_or(80);
                fnv_sim::custom_tweaks::set_sofia_input_buffer_ms(val);
                true
            },
            save: |_| fnv_sim::custom_tweaks::sofia_input_buffer_ms().to_string(),
            load: |_, s| {
                if let Ok(v) = s.trim().parse::<u32>() {
                    fnv_sim::custom_tweaks::set_sofia_input_buffer_ms(v);
                    return true;
                }
                false
            },
            ask_keep: false,
        },
    );

    const SWAPCHAIN_LATENCY_CHOICES: &[(&str, u32)] = &[("Auto", 0), ("1 Frame", 1), ("2 Frames", 2), ("3 Frames", 3)];
    add_choice_list(
        app,
        Setting {
            key: "sofia-swapchain-latency",
            group: GROUP_WORLD,
            label: "Swapchain max latency",
            note: "Caps in-flight GPU frames (1 = lowest latency, 2 = balanced, Auto = driver default). Takes effect on next launch (NVF_SWAPCHAIN_LATENCY env var overrides).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| SWAPCHAIN_LATENCY_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::custom_tweaks::sofia_swapchain_latency();
                SWAPCHAIN_LATENCY_CHOICES.iter().find(|(_, v)| *v == cur).map(|(n, _)| *n).unwrap_or("Auto").to_string()
            },
            pick: |_, name| {
                let val = SWAPCHAIN_LATENCY_CHOICES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v).unwrap_or(0);
                fnv_sim::custom_tweaks::set_sofia_swapchain_latency(val);
                true
            },
            save: |_| fnv_sim::custom_tweaks::sofia_swapchain_latency().to_string(),
            load: |_, s| {
                if let Ok(v) = s.trim().parse::<u32>() {
                    fnv_sim::custom_tweaks::set_sofia_swapchain_latency(v);
                    return true;
                }
                false
            },
            ask_keep: false,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-realistic-ballistics",
            group: GROUP_WORLD,
            label: "Realistic ballistics",
            note: "On: replaces player hitscan ballistic rounds with physical projectiles (muzzle velocity, gravity drop, zeroing, optional Config/PBB/*.ini overrides).",
            switches: "",
            get: |_| fnv_sim::realistic_gunplay::realistic_ballistics(),
            set: |_, on| fnv_sim::realistic_gunplay::set_realistic_ballistics(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-npc-ballistics",
            group: GROUP_WORLD,
            label: "NPC realistic ballistics (disable AI hitscan)",
            note: "Off (default): NPCs keep vanilla hitscan bullets. On: NPCs also shoot physical ballistic projectiles with travel time and drop (requires Realistic ballistics).",
            switches: "",
            get: |_| fnv_sim::realistic_gunplay::npc_ballistics(),
            set: |_, on| fnv_sim::realistic_gunplay::set_npc_ballistics(on),
            slider: None,
        },
    );

    const GRAV_CHOICES: &[(&str, f32)] = &[("0.5x", 0.5), ("1.0x", 1.0), ("1.5x", 1.5), ("2.0x", 2.0)];
    add_choice_list(
        app,
        Setting {
            key: "ballistics-gravity-mult",
            group: GROUP_WORLD,
            label: "Ballistics gravity multiplier",
            note: "Scales ballistic projectile gravity drop (1.0x = Earth gravity 9.81 m/s²).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| GRAV_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| format!("{:.1}x", fnv_sim::realistic_gunplay::ballistics_gravity_mult()),
            pick: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<f32>().unwrap_or(1.0);
                fnv_sim::realistic_gunplay::set_ballistics_gravity_mult(val);
                true
            },
            save: |_| format!("{:.1}x", fnv_sim::realistic_gunplay::ballistics_gravity_mult()),
            load: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<f32>().unwrap_or(1.0);
                fnv_sim::realistic_gunplay::set_ballistics_gravity_mult(val);
                true
            },
            ask_keep: false,
        },
    );

    add_setting(
        app,
        Setting {
            key: "ballistics-drag",
            group: GROUP_WORLD,
            label: "Aerodynamic drag",
            note: "On: ballistic rounds lose velocity over distance and drop steeper at long range.",
            switches: "",
            get: |_| fnv_sim::realistic_gunplay::ballistics_drag(),
            set: |_, on| fnv_sim::realistic_gunplay::set_ballistics_drag(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-realistic-spread",
            group: GROUP_WORLD,
            label: "Realistic spread & recoil bloom",
            note: "On: tight ADS first-shot precision with sustained-fire bloom, movement/crouch, Strength, crippled arm, and weapon condition modifiers.",
            switches: "",
            get: |_| fnv_sim::realistic_gunplay::realistic_spread(),
            set: |_, on| fnv_sim::realistic_gunplay::set_realistic_spread(on),
            slider: None,
        },
    );

    const BLOOM_CHOICES: &[(&str, f32)] = &[("1.5x", 1.5), ("2.0x", 2.0), ("2.5x", 2.5)];
    add_choice_list(
        app,
        Setting {
            key: "spread-bloom-cap",
            group: GROUP_WORLD,
            label: "Spread bloom cap",
            note: "Maximum sustained-fire spread multiplier (default 2.0x).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| BLOOM_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| format!("{:.1}x", fnv_sim::realistic_gunplay::spread_bloom_cap()),
            pick: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<f32>().unwrap_or(2.0);
                fnv_sim::realistic_gunplay::set_spread_bloom_cap(val);
                true
            },
            save: |_| format!("{:.1}x", fnv_sim::realistic_gunplay::spread_bloom_cap()),
            load: |_, name| {
                let val = name.trim().trim_end_matches('x').parse::<f32>().unwrap_or(2.0);
                fnv_sim::realistic_gunplay::set_spread_bloom_cap(val);
                true
            },
            ask_keep: false,
        },
    );

    const SETTLE_CHOICES: &[(&str, f32)] = &[("1.0s", 1.0), ("1.5s", 1.5), ("2.0s", 2.0), ("3.0s", 3.0)];
    add_choice_list(
        app,
        Setting {
            key: "spread-settle-time",
            group: GROUP_WORLD,
            label: "Spread settle time",
            note: "Time without firing before sustained-fire bloom resets (default 2.0s).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| SETTLE_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| format!("{:.1}s", fnv_sim::realistic_gunplay::spread_settle_time()),
            pick: |_, name| {
                let val = name.trim().trim_end_matches('s').parse::<f32>().unwrap_or(2.0);
                fnv_sim::realistic_gunplay::set_spread_settle_time(val);
                true
            },
            save: |_| format!("{:.1}s", fnv_sim::realistic_gunplay::spread_settle_time()),
            load: |_, name| {
                let val = name.trim().trim_end_matches('s').parse::<f32>().unwrap_or(2.0);
                fnv_sim::realistic_gunplay::set_spread_settle_time(val);
                true
            },
            ask_keep: false,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-overpenetration",
            group: GROUP_WORLD,
            label: "Armor & body over-penetration",
            note: "On: high-energy/AP ballistic rounds can punch through armor and flesh to hit targets behind (Hollow Point never over-penetrates).",
            switches: "",
            get: |_| fnv_sim::realistic_gunplay::overpenetration(),
            set: |_, on| fnv_sim::realistic_gunplay::set_overpenetration(on),
            slider: None,
        },
    );

    const OVERPEN_CHOICES: &[(&str, u32)] = &[("2", 2), ("3", 3), ("4", 4)];
    add_choice_list(
        app,
        Setting {
            key: "overpen-max-targets",
            group: GROUP_WORLD,
            label: "Over-penetration max targets",
            note: "Maximum actors a single over-penetrating round can hit (default 3).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| OVERPEN_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| format!("{}", fnv_sim::realistic_gunplay::overpen_max_targets()),
            pick: |_, name| {
                let val = name.trim().parse::<u32>().unwrap_or(3);
                fnv_sim::realistic_gunplay::set_overpen_max_targets(val);
                true
            },
            save: |_| format!("{}", fnv_sim::realistic_gunplay::overpen_max_targets()),
            load: |_, name| {
                let val = name.trim().parse::<u32>().unwrap_or(3);
                fnv_sim::realistic_gunplay::set_overpen_max_targets(val);
                true
            },
            ask_keep: false,
        },
    );

    // ---- Sofia Stealth (inspired by Advanced Stealth) ----
    add_setting(
        app,
        Setting {
            key: "sofia-stealth-indicators",
            group: GROUP_WORLD,
            label: "Detection indicators above heads",
            note: "On: displays floating '?' / '!' and a filling suspicion bar above nearby NPCs' heads.",
            switches: "",
            get: |_| fnv_sim::sofia_stealth::stealth_indicators(),
            set: |_, on| fnv_sim::sofia_stealth::set_stealth_indicators(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-stealth-dir-ring",
            group: GROUP_WORLD,
            label: "Directional detection ring",
            note: "On: displays a Ubisoft-style directional detection indicator around your crosshair pointing toward NPCs spotting you.",
            switches: "",
            get: |_| fnv_sim::sofia_stealth::stealth_dir_ring(),
            set: |_, on| fnv_sim::sofia_stealth::set_stealth_dir_ring(on),
            slider: None,
        },
    );

    const STEALTH_RANGE_CHOICES: &[(&str, u32)] = &[("Perception", 0), ("1000", 1000), ("1500", 1500), ("2500", 2500), ("4000", 4000), ("6000", 6000)];
    add_choice_list(
        app,
        Setting {
            key: "sofia-stealth-indicator-range",
            group: GROUP_WORLD,
            label: "Detection indicator distance",
            note: "Max distance at which overhead & directional stealth indicators appear (Perception = Perception x 300, matching the compass).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| STEALTH_RANGE_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let cur = fnv_sim::sofia_stealth::stealth_indicator_range() as u32;
                if cur == 0 { "Perception".to_string() } else { format!("{cur}") }
            },
            pick: |_, name| {
                let val = if name.trim().eq_ignore_ascii_case("Perception") {
                    0
                } else {
                    name.trim().parse::<u32>().unwrap_or(2500)
                };
                fnv_sim::sofia_stealth::set_stealth_indicator_range(val);
                true
            },
            save: |_| {
                let cur = fnv_sim::sofia_stealth::stealth_indicator_range() as u32;
                if cur == 0 { "Perception".to_string() } else { format!("{cur}") }
            },
            load: |_, name| {
                let val = if name.trim().eq_ignore_ascii_case("Perception") {
                    0
                } else {
                    name.trim().parse::<u32>().unwrap_or(2500)
                };
                fnv_sim::sofia_stealth::set_stealth_indicator_range(val);
                true
            },
            ask_keep: false,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-stealth-lures",
            group: GROUP_WORLD,
            label: "Impact / distraction lures",
            note: "On: shooting a wall/surface with a silenced weapon or hitting nearby surfaces draws nearby unaware guards to investigate the impact point.",
            switches: "",
            get: |_| fnv_sim::sofia_stealth::stealth_lures(),
            set: |_, on| fnv_sim::sofia_stealth::set_stealth_lures(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-stealth-bush-conceal",
            group: GROUP_WORLD,
            label: "Bush & foliage concealment",
            note: "On: crouching inside bushes or foliage (with Pip-Boy light off) reduces your effective light level by 70%, lowering the LIGHT meter and making you harder to spot.",
            switches: "",
            get: |_| fnv_sim::sofia_stealth::stealth_bush_conceal(),
            set: |_, on| fnv_sim::sofia_stealth::set_stealth_bush_conceal(on),
            slider: None,
        },
    );

    add_choice_list(
        app,
        Setting {
            key: "sofia-stealth-difficulty",
            group: GROUP_WORLD,
            label: "Stealth difficulty preset",
            note: "Preset for NPC sight distance, hearing distance, and spot speed (Vanilla = 1.0x default, Forgiving = 0.75x/0.7x, Tactical = 1.25x/1.35x, Hardcore = 1.5x/1.75x). Tweaking any slider below switches to Custom.",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| vec![
                "Vanilla".to_string(),
                "Forgiving".to_string(),
                "Tactical".to_string(),
                "Hardcore".to_string(),
            ],
            chosen: |_| fnv_sim::sofia_stealth::stealth_difficulty_name().to_string(),
            pick: |_, name| {
                let v = match name.trim() {
                    "Forgiving" => 1,
                    "Tactical" => 2,
                    "Hardcore" => 3,
                    _ => 0,
                };
                fnv_sim::sofia_stealth::set_stealth_difficulty(v);
                true
            },
            save: |_| fnv_sim::sofia_stealth::stealth_difficulty_name().to_string(),
            load: |_, name| {
                match name.trim() {
                    "Vanilla" => fnv_sim::sofia_stealth::set_stealth_difficulty(0),
                    "Forgiving" => fnv_sim::sofia_stealth::set_stealth_difficulty(1),
                    "Tactical" => fnv_sim::sofia_stealth::set_stealth_difficulty(2),
                    "Hardcore" => fnv_sim::sofia_stealth::set_stealth_difficulty(3),
                    _ => {} // Custom: individual multipliers load themselves
                }
                true
            },
            ask_keep: false,
        },
    );

    const STEALTH_DIST_MULTS: &[(&str, f32)] = &[
        ("0.5x", 0.50),
        ("0.75x", 0.75),
        ("1.0x", 1.00),
        ("1.25x", 1.25),
        ("1.5x", 1.50),
        ("2.0x", 2.00),
    ];
    const STEALTH_SPOT_MULTS: &[(&str, f32)] = &[
        ("0.5x", 0.50),
        ("0.7x", 0.70),
        ("1.0x", 1.00),
        ("1.35x", 1.35),
        ("1.75x", 1.75),
        ("2.5x", 2.50),
    ];

    add_choice_list(
        app,
        Setting {
            key: "sofia-stealth-sight-mult",
            group: GROUP_WORLD,
            label: "NPC sight distance",
            note: "Multiplier on how far NPCs can spot you visually (1.0x = Vanilla).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| STEALTH_DIST_MULTS.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let v = fnv_sim::sofia_stealth::stealth_sight_mult();
                STEALTH_DIST_MULTS
                    .iter()
                    .min_by(|a, b| (a.1 - v).abs().total_cmp(&(b.1 - v).abs()))
                    .map_or("1.0x", |(n, _)| *n)
                    .to_string()
            },
            pick: |_, name| {
                let v = STEALTH_DIST_MULTS.iter().find(|(n, _)| *n == name.trim()).map_or(1.0, |(_, x)| *x);
                fnv_sim::sofia_stealth::set_stealth_sight_mult(v);
                true
            },
            save: |_| format!("{:.2}", fnv_sim::sofia_stealth::stealth_sight_mult()),
            load: |_, name| {
                let v = name.trim().trim_end_matches('x').parse::<f32>().unwrap_or(1.0);
                fnv_sim::sofia_stealth::set_stealth_sight_mult(v);
                true
            },
            ask_keep: false,
        },
    );

    add_choice_list(
        app,
        Setting {
            key: "sofia-stealth-hear-mult",
            group: GROUP_WORLD,
            label: "NPC hearing distance",
            note: "Multiplier on how far NPCs can hear your footsteps, shots, and noises (1.0x = Vanilla).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| STEALTH_DIST_MULTS.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let v = fnv_sim::sofia_stealth::stealth_hear_mult();
                STEALTH_DIST_MULTS
                    .iter()
                    .min_by(|a, b| (a.1 - v).abs().total_cmp(&(b.1 - v).abs()))
                    .map_or("1.0x", |(n, _)| *n)
                    .to_string()
            },
            pick: |_, name| {
                let v = STEALTH_DIST_MULTS.iter().find(|(n, _)| *n == name.trim()).map_or(1.0, |(_, x)| *x);
                fnv_sim::sofia_stealth::set_stealth_hear_mult(v);
                true
            },
            save: |_| format!("{:.2}", fnv_sim::sofia_stealth::stealth_hear_mult()),
            load: |_, name| {
                let v = name.trim().trim_end_matches('x').parse::<f32>().unwrap_or(1.0);
                fnv_sim::sofia_stealth::set_stealth_hear_mult(v);
                true
            },
            ask_keep: false,
        },
    );

    add_choice_list(
        app,
        Setting {
            key: "sofia-stealth-spot-mult",
            group: GROUP_WORLD,
            label: "NPC spot speed",
            note: "Multiplier on how quickly NPCs visually detect you (1.0x = Vanilla; lower = slower to spot, higher = faster).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| STEALTH_SPOT_MULTS.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| {
                let v = fnv_sim::sofia_stealth::stealth_spot_mult();
                STEALTH_SPOT_MULTS
                    .iter()
                    .min_by(|a, b| (a.1 - v).abs().total_cmp(&(b.1 - v).abs()))
                    .map_or("1.0x", |(n, _)| *n)
                    .to_string()
            },
            pick: |_, name| {
                let v = STEALTH_SPOT_MULTS.iter().find(|(n, _)| *n == name.trim()).map_or(1.0, |(_, x)| *x);
                fnv_sim::sofia_stealth::set_stealth_spot_mult(v);
                true
            },
            save: |_| format!("{:.2}", fnv_sim::sofia_stealth::stealth_spot_mult()),
            load: |_, name| {
                let v = name.trim().trim_end_matches('x').parse::<f32>().unwrap_or(1.0);
                fnv_sim::sofia_stealth::set_stealth_spot_mult(v);
                true
            },
            ask_keep: false,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-stealth-vision",
            group: GROUP_WORLD,
            label: "Peripheral vision & darkness stealth",
            note: "On: NPCs use a non-linear peripheral vision cone, darkness/crouch sight scaling, and gradual suspicion build/decay.",
            switches: "",
            get: |_| fnv_sim::sofia_stealth::stealth_vision(),
            set: |_, on| fnv_sim::sofia_stealth::set_stealth_vision(on),
            slider: None,
        },
    );

    const STEALTH_FOV_CHOICES: &[(&str, u32)] = &[("75°", 75), ("92°", 92), ("110°", 110), ("130°", 130)];
    add_choice_list(
        app,
        Setting {
            key: "sofia-stealth-fov",
            group: GROUP_WORLD,
            label: "NPC vision cone FOV",
            note: "Horizontal NPC vision cone width in degrees (default 92°).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| STEALTH_FOV_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| format!("{}°", fnv_sim::sofia_stealth::stealth_fov() as u32),
            pick: |_, name| {
                let val = name.trim().trim_end_matches('°').parse::<u32>().unwrap_or(92);
                fnv_sim::sofia_stealth::set_stealth_fov(val);
                true
            },
            save: |_| format!("{}", fnv_sim::sofia_stealth::stealth_fov() as u32),
            load: |_, name| {
                let val = name.trim().trim_end_matches('°').parse::<u32>().unwrap_or(92);
                fnv_sim::sofia_stealth::set_stealth_fov(val);
                true
            },
            ask_keep: false,
        },
    );

    const STEALTH_DET_CHOICES: &[(&str, f32)] = &[("0.4s", 0.4), ("0.6s", 0.6), ("1.0s", 1.0), ("1.5s", 1.5), ("2.5s", 2.5)];
    add_choice_list(
        app,
        Setting {
            key: "sofia-stealth-detection-time",
            group: GROUP_WORLD,
            label: "Base detection time",
            note: "Base seconds for an NPC to reach full detection in clear sight (default 0.6s).",
            switches: "",
            get: |_| false,
            set: |_, _| {},
            slider: None,
        },
        ChoiceList {
            names: |_| STEALTH_DET_CHOICES.iter().map(|(n, _)| (*n).to_string()).collect(),
            chosen: |_| format!("{:.1}s", fnv_sim::sofia_stealth::stealth_detection_time()),
            pick: |_, name| {
                let val = name.trim().trim_end_matches('s').parse::<f32>().unwrap_or(0.6);
                fnv_sim::sofia_stealth::set_stealth_detection_time(val);
                true
            },
            save: |_| format!("{:.1}s", fnv_sim::sofia_stealth::stealth_detection_time()),
            load: |_, name| {
                let val = name.trim().trim_end_matches('s').parse::<f32>().unwrap_or(0.6);
                fnv_sim::sofia_stealth::set_stealth_detection_time(val);
                true
            },
            ask_keep: false,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-stealth-actions",
            group: GROUP_WORLD,
            label: "Action suspicion multipliers",
            note: "On: drawn weapons (1.75x), dragging bodies (2.5x), and recent shots (3.0x) speed up NPC detection.",
            switches: "",
            get: |_| fnv_sim::sofia_stealth::stealth_actions(),
            set: |_, on| fnv_sim::sofia_stealth::set_stealth_actions(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-stealth-hearing",
            group: GROUP_WORLD,
            label: "Wall-attenuated hearing & sound error",
            note: "On: walls muffle sound (0.4x), faint sounds trigger a glance instead of full alert, and distant sounds have location error.",
            switches: "",
            get: |_| fnv_sim::sofia_stealth::stealth_hearing(),
            set: |_, on| fnv_sim::sofia_stealth::set_stealth_hearing(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-stealth-silent-crouch",
            group: GROUP_WORLD,
            label: "Silent crouch footsteps",
            note: "On: crouching silences movement footsteps; only fast movement/sprinting is audible.",
            switches: "",
            get: |_| fnv_sim::sofia_stealth::stealth_silent_crouch(),
            set: |_, on| fnv_sim::sofia_stealth::set_stealth_silent_crouch(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-stealth-quiet-walk",
            group: GROUP_WORLD,
            label: "Quiet walking footsteps",
            note: "On: walking (instead of running) reduces footstep noise (0.65x sneaking, 0.75x standing).",
            switches: "",
            get: |_| fnv_sim::sofia_stealth::stealth_quiet_walk(),
            set: |_, on| fnv_sim::sofia_stealth::set_stealth_quiet_walk(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-stealth-smart-search",
            group: GROUP_WORLD,
            label: "Smart search & single-responder noise",
            note: "On: Lost searches expand outward by sector, and low-priority noises send only the nearest eligible guard.",
            switches: "",
            get: |_| fnv_sim::sofia_stealth::stealth_smart_search(),
            set: |_, on| fnv_sim::sofia_stealth::set_stealth_smart_search(on),
            slider: None,
        },
    );

    add_setting(
        app,
        Setting {
            key: "sofia-stealth-body-discovery",
            group: GROUP_WORLD,
            label: "Corpse discovery alerts",
            note: "On: a guard spotting a corpse raises a search alarm at that body, with a 60-second memory that prevents repeated discoveries.",
            switches: "",
            get: |_| fnv_sim::sofia_stealth::stealth_body_discovery(),
            set: |_, on| fnv_sim::sofia_stealth::set_stealth_body_discovery(on),
            slider: None,
        },
    );
}

/// Runtime system for `bullet-time`: hold the rebindable `Control::BulletTime` control (bindable
/// to any key, mouse button including Mouse 4/5, or gamepad button in Controls) during gameplay to
/// slow `Time<Virtual>` to `bullet-time-speed` while draining `bullet-time-drain` AP per real second.
pub(super) fn tick_sofia_bullet_time(
    input: nvf_play::bindings::ControlInput,
    real: Res<Time<Real>>,
    clock: Res<Time<Virtual>>,
    mut script: Option<ResMut<nvf_play::script::ScriptState>>,
    mut sim: Option<ResMut<nvf_play::sim::SimState>>,
    mut active: Local<bool>,
) {
    let enabled = fnv_sim::custom_tweaks::bullet_time();
    let pressed = input.pressed(nvf_play::bindings::Control::BulletTime);
    let held = enabled && pressed;
    let mut should_slow = false;
    if held && !clock.is_paused() {
        if let (Some(rt), Some(sim)) = (script.as_deref_mut().and_then(|s| s.rt.as_mut()), sim.as_deref_mut()) {
            if rt.game.menu.is_none() && rt.game.dialogue.is_none() {
                let drain = fnv_sim::custom_tweaks::bullet_time_drain() as f64;
                if drain <= 0.0 {
                    should_slow = true;
                } else {
                    let cost = drain * f64::from(real.delta_secs());
                    let ap = nvf_play::script::with_world(rt, sim, |rt| {
                        fnv_game::functions::actor_value(&mut rt.game, fnv_sim::FormId::PLAYER_REF, fnv_game::actor_values::ACTION_POINTS).unwrap_or(0.0)
                    });
                    if ap > 0.5 {
                        nvf_play::script::with_world(rt, sim, |rt| {
                            fnv_game::functions::add_actor_value_damage(&mut rt.game, fnv_sim::FormId::PLAYER_REF, fnv_game::actor_values::ACTION_POINTS, cost.min(ap));
                        });
                        should_slow = true;
                    }
                }
            }
        }
    }
    if should_slow {
        fnv_sim::custom_tweaks::set_bullet_time_active_pct(fnv_sim::custom_tweaks::bullet_time_speed_pct());
        *active = true;
    } else if *active {
        fnv_sim::custom_tweaks::set_bullet_time_active_pct(100);
        *active = false;
    }
}

/// Runtime system for `group-loot`: when enabled and looking at a dead corpse (`Action::Search`),
/// pressing `T` gathers items from all dead actor corpses (`ACHR`/`ACRE`/`NPC_`/`CREA` — strictly
/// corpses ONLY, never containers) within `group-loot-range` game units into the aimed corpse and
/// opens its loot menu. When not looking at a corpse, `T` opens the Wait menu as normal.
pub(super) fn tick_sofia_group_loot(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<nvf_play::PlayState>>,
    target: Option<Res<nvf_play::activate::Target>>,
    mut script: Option<ResMut<nvf_play::script::ScriptState>>,
    mut sim: Option<ResMut<nvf_play::sim::SimState>>,
    mut open: MessageWriter<nvf_play::OpenContainer>,
) {
    if !fnv_sim::custom_tweaks::group_loot() || !keys.just_pressed(KeyCode::KeyT) {
        return;
    }
    if *state.get() != nvf_play::PlayState::Playing {
        return;
    }
    let Some(aimed) = target
        .as_deref()
        .and_then(|t| t.0.as_ref())
        .filter(|t| t.action == nvf_play::activate::outcome::Action::Search)
    else {
        return;
    };
    let aimed_id = fnv_sim::FormId(aimed.form_id);
    let (Some(rt), Some(sim)) = (script.as_deref_mut().and_then(|s| s.rt.as_mut()), sim.as_deref_mut()) else {
        return;
    };
    if rt.game.menu.is_some() || rt.game.dialogue.is_some() {
        return;
    }
    let range = fnv_sim::custom_tweaks::group_loot_range();
    let range_sq = range * range;
    let target = nvf_play::script::with_world(rt, sim, |rt| {
        let g = &mut rt.game;
        let dest = g.ash_pile_source(aimed_id).unwrap_or(aimed_id);
        let player_pos = g.world.peek(fnv_sim::FormId::PLAYER_REF).map(|s| s.pos)?;
        let mut seen = std::collections::HashSet::new();
        seen.insert(dest);
        let placed = g.world.placed;
        let mut listed: Vec<fnv_sim::FormId> = g
            .loaded_cells
            .iter()
            .filter_map(|c| placed.by_cell.get(c))
            .flatten()
            .copied()
            .chain(g.moved.iter().copied())
            .collect();
        for c in &g.loaded_cells {
            g.world.changed_in_cell(*c, &mut listed);
        }
        for r in listed {
            if r == fnv_sim::FormId::PLAYER_REF || !seen.insert(r) {
                continue;
            }
            // Strictly corpses only (NPC_ / CREA actors) — never containers (CONT).
            let is_corpse_actor = placed
                .get(r)
                .is_some_and(|p| matches!(&p.sig, b"ACHR" | b"ACRE"))
                || g.world
                    .peek(r)
                    .and_then(|s| g.world.forms.sigs.get(&s.base))
                    .is_some_and(|sig| matches!(sig, b"NPC_" | b"CREA"));
            if !is_corpse_actor || !g.present(r) || !g.is_dead(r) {
                continue;
            }
            let Some(pos) = g.world.peek(r).map(|s| s.pos).or_else(|| placed.get(r).map(|p| p.pos)) else {
                continue;
            };
            let dx = pos[0] - player_pos[0];
            let dy = pos[1] - player_pos[1];
            let dz = pos[2] - player_pos[2];
            if dx * dx + dy * dy + dz * dz <= range_sq {
                let _ = g.world.transfer_all_owned(r, dest, true);
            }
        }
        Some(dest)
    });
    if let Some(corpse) = target {
        open.write(nvf_play::OpenContainer { container: corpse.0 });
    }
}

#[derive(Default)]
pub(super) struct CompanionReviveState {
    downed: bool,
    rescuer: Option<fnv_sim::FormId>,
    rescuer_name: String,
    timer: f32,
}

/// Runtime system for `sofia-companion-revive`: in single-player, if the player's HP drops to
/// fatal while a living humanoid companion (`NPC_` teammate) is present, enter co-op Downed UI
/// so the companion rushes to revive you (or press `E` to take over & revive). If the companion
/// dies while you are downed, Game Over triggers normally.
pub(super) fn tick_sofia_companion_revive(
    keys: Res<ButtonInput<KeyCode>>,
    real: Res<Time<Real>>,
    state: Res<State<nvf_play::PlayState>>,
    mut script: Option<ResMut<nvf_play::script::ScriptState>>,
    mut sim: Option<ResMut<nvf_play::sim::SimState>>,
    mut screen: Option<ResMut<nvf_play::coop_downed::DownedScreen>>,
    mut st: Local<CompanionReviveState>,
) {
    if !fnv_sim::custom_tweaks::companion_revive() || *state.get() != nvf_play::PlayState::Playing {
        if st.downed {
            st.downed = false;
            st.rescuer = None;
            fnv_sim::custom_tweaks::sofia_set_reviving_companion(0);
            fnv_sim::custom_tweaks::sofia_set_reviving_companion(if st.downed {
        st.rescuer.map_or(0, |f| f.0)
    } else {
        0
    });

    if let Some(s) = screen.as_deref_mut() {
                s.0 = None;
            }
        }
        return;
    }
    let (Some(rt), Some(sim)) = (script.as_deref_mut().and_then(|s| s.rt.as_mut()), sim.as_deref_mut()) else {
        return;
    };
    if !st.downed {
        let (hp, max_hp) = rt.game.health_now_and_full(fnv_sim::FormId::PLAYER_REF);
        if max_hp <= 0.0 || hp > (max_hp * 0.05).max(5.0) {
            return;
        }
    }
    let dt = real.delta_secs();
    let e_pressed = keys.just_pressed(KeyCode::KeyE);

    enum Action {
        None,
        Show(nvf_play::coop_downed::Downed),
        Clear,
    }

    let action = nvf_play::script::with_world(rt, sim, |rt| {
        let g = &mut rt.game;
        let (hp, max_hp) = g.health_now_and_full(fnv_sim::FormId::PLAYER_REF);
        if max_hp <= 0.0 {
            return Action::None;
        }

        // Find nearest living humanoid companion (`NPC_` teammate).
        let player_pos = g.world.peek(fnv_sim::FormId::PLAYER_REF).map(|s| s.pos).unwrap_or([0.0; 3]);
        let living_humanoid = |g: &fnv_game::Game<'_>| -> Option<(fnv_sim::FormId, String, f32)> {
            g.extra
                .iter()
                .filter(|(&r, e)| {
                    e.teammate
                        && !e.dead
                        && g.world
                            .peek(r)
                            .and_then(|s| g.world.forms.sigs.get(&s.base))
                            .is_some_and(|sig| sig == b"NPC_")
                })
                .filter_map(|(&r, _)| {
                    let pos = g.world.peek(r).map(|s| s.pos)?;
                    let d = (pos[0] - player_pos[0]).hypot(pos[1] - player_pos[1]);
                    let name = g
                        .data
                        .full_names
                        .get(&r)
                        .cloned()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "Companion".to_string());
                    Some((r, name, d))
                })
                .min_by(|a, b| a.2.total_cmp(&b.2))
        };

        if !st.downed {
            // Trigger Last Stand when HP drops to critical (<= 5% or <= 5 HP) with a living humanoid companion.
            if hp > 0.0 && hp <= (max_hp * 0.05).max(5.0) {
                if let Some((comp_id, comp_name, _)) = living_humanoid(g) {
                    st.downed = true;
                    st.rescuer = Some(comp_id);
                    st.rescuer_name = comp_name.clone();
                    st.timer = 4.5;
                    return Action::Show(nvf_play::coop_downed::Downed::Reviving { by: comp_name });
                }
            }
            return Action::None;
        }

        // Already downed: check if rescuer (or any humanoid companion) is still alive.
        let Some((comp_id, comp_name, dist)) = living_humanoid(g) else {
            // All humanoid companions died -> Game Over!
            st.downed = false;
            st.rescuer = None;
            fnv_game::functions::add_actor_value_damage(g, fnv_sim::FormId::PLAYER_REF, fnv_game::actor_values::HEALTH, max_hp);
            return Action::Clear;
        };
        st.rescuer = Some(comp_id);
        st.rescuer_name = comp_name.clone();

        // Keep player alive at 1 HP while companion is reviving.
        if hp < 1.0 {
            let heal = 1.0 - hp;
            fnv_game::functions::add_actor_value_damage(g, fnv_sim::FormId::PLAYER_REF, fnv_game::actor_values::HEALTH, -heal);
        }

        // Move companion toward player if far, or tick revive timer.
        if dist < 200.0 {
            st.timer -= dt;
        } else {
            st.timer -= dt * 0.5;
        }

        // Complete revive when timer finishes OR player presses E to take over & revive.
        if st.timer <= 0.0 || e_pressed {
            let target_hp = max_hp * 0.35;
            if hp < target_hp {
                fnv_game::functions::add_actor_value_damage(
                    g,
                    fnv_sim::FormId::PLAYER_REF,
                    fnv_game::actor_values::HEALTH,
                    -(target_hp - hp),
                );
            }
            st.downed = false;
            st.rescuer = None;
            return Action::Clear;
        }

        Action::Show(nvf_play::coop_downed::Downed::Reviving { by: comp_name })
    });

    fnv_sim::custom_tweaks::sofia_set_reviving_companion(if st.downed {
        st.rescuer.map_or(0, |f| f.0)
    } else {
        0
    });

    if let Some(s) = screen.as_deref_mut() {
        match action {
            Action::Show(d) => s.0 = Some(d),
            Action::Clear => s.0 = None,
            Action::None => {}
        }
    }
}

/// Runtime system for `sofia-no-world-borders`: toggles `INVISIBLE_WALL` on the player's
/// character controller so the player can walk past world border barriers live.
pub(super) fn tick_sofia_no_world_borders(mut phys: Option<ResMut<nvf_play::phys::PhysState>>) {
    let Some(phys) = phys.as_deref_mut() else {
        return;
    };
    let Some(ch) = phys.player.as_mut() else {
        return;
    };
    let mut layers = fnv_phys::layers::character_ignores();
    if fnv_sim::custom_tweaks::no_world_borders() {
        layers.insert(fnv_phys::layers::INVISIBLE_WALL);
    }
    ch.ignore_layers = layers;
}

/// Runtime system for `sofia-subtick-aim`: tracks per-frame camera `(yaw, pitch)` delta so
/// `combat.rs` can compensate for half-frame mouse flick quantization on shot frames.
pub(super) fn tick_sofia_subtick_aim(
    player: Option<Res<nvf_play::player::Player>>,
    mut prev: Local<Option<(f32, f32)>>,
) {
    if !fnv_sim::realistic_gunplay::subtick_aim() {
        *prev = None;
        fnv_sim::realistic_gunplay::clear_subtick_frame_delta();
        return;
    }
    let Some(p) = player else {
        *prev = None;
        fnv_sim::realistic_gunplay::clear_subtick_frame_delta();
        return;
    };
    if let Some((py, pp)) = *prev {
        let mut dy = p.heading - py;
        if dy > std::f32::consts::PI {
            dy -= std::f32::consts::TAU;
        } else if dy < -std::f32::consts::PI {
            dy += std::f32::consts::TAU;
        }
        let dp = p.pitch - pp;
        fnv_sim::realistic_gunplay::record_subtick_frame_delta(dy, dp);
    }
    *prev = Some((p.heading, p.pitch));
}

/// Runtime system for `sofia-stealth-lures`: when a player shot/object hits a world surface,
/// turns and draws the nearest unaware guard within 650 units toward the impact point.
pub(super) fn tick_sofia_stealth_lures(
    time: Res<Time>,
    state: Res<State<nvf_play::PlayState>>,
    mut script: Option<ResMut<nvf_play::script::ScriptState>>,
    mut sim: Option<ResMut<nvf_play::sim::SimState>>,
) {
    let dt = time.delta_secs();
    if *state.get() != nvf_play::PlayState::Playing || !fnv_sim::sofia_stealth::tick_impact_lures(dt) {
        return;
    }
    let lures = fnv_sim::sofia_stealth::impact_lures_snapshot();
    if lures.is_empty() {
        return;
    }
    let (Some(rt), Some(sim)) = (script.as_deref_mut().and_then(|s| s.rt.as_mut()), sim.as_deref_mut()) else {
        return;
    };
    nvf_play::script::with_world(rt, sim, |rt| {
        let g = &mut rt.game;
        let placed = g.world.placed;
        let mut closest: Option<(fnv_sim::FormId, [f32; 3], [f32; 3], f32)> = None;
        for &r in g
            .loaded_cells
            .iter()
            .filter_map(|c| placed.by_cell.get(c))
            .flatten()
        {
            if r == fnv_sim::FormId::PLAYER_REF
                || !placed.get(r).is_some_and(|p| matches!(&p.sig, b"ACHR" | b"ACRE"))
                || !g.present(r)
                || g.is_dead(r)
                || g.extra.get(&r).is_some_and(|e| e.teammate)
                || g.awareness.state(r) != fnv_game::awareness::State::Normal
                || g.in_combat_with(fnv_sim::FormId::PLAYER_REF, r)
            {
                continue;
            }
            let Some(pos) = g.world.peek(r).map(|s| s.pos) else { continue };
            for lure in &lures {
                let dist = (lure.pos[0] - pos[0]).hypot(lure.pos[1] - pos[1]);
                if dist <= lure.range && closest.as_ref().is_none_or(|(_, _, _, best)| dist < *best) {
                    closest = Some((r, pos, lure.pos, dist));
                }
            }
        }
        let Some((r, pos, lure, dist)) = closest else { return };
        if dist > 48.0 {
            let dx = lure[0] - pos[0];
            let dy = lure[1] - pos[1];
            let yaw = dx.atan2(dy);
            let step = (90.0 * dt).min(dist - 48.0);
            if let Ok(s) = g.world.get(r) {
                s.pos[0] += (dx / dist) * step;
                s.pos[1] += (dy / dist) * step;
                s.rot[2] = yaw;
            }
        }
    });
}
