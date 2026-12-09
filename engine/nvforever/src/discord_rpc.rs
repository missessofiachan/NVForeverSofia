//! Discord Rich Presence (desktop only): shows character name, level, health %, weapon, and location.

use bevy::prelude::*;

#[cfg(not(target_os = "android"))]
const APP_ID: &str = "1578550802757324925";

pub struct DiscordRpcPlugin;

impl Plugin for DiscordRpcPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(not(target_os = "android"))]
        app.insert_resource(desktop::RpcState::new())
            .add_systems(Update, desktop::update);
        #[cfg(target_os = "android")]
        let _ = app;
    }
}

#[cfg(not(target_os = "android"))]
mod desktop {
    use super::APP_ID;
    use bevy::prelude::*;
    use discord_rich_presence::{activity, DiscordIpc, DiscordIpcClient};
    use fnv_sim::FormId;
    use std::sync::mpsc::{self, SyncSender};
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    const POLL_INTERVAL: Duration = Duration::from_secs(5);
    const RETRY_INTERVAL: Duration = Duration::from_secs(30);

    #[derive(Resource)]
    pub struct RpcState {
        tx: SyncSender<(String, String)>,
        last_poll: Instant,
        last_sent: Option<(String, String)>,
        // Cached map markers for the current worldspace so we don't scan all placed refs every 5s.
        marker_cache: Option<(u32, Vec<(f32, f32, String)>)>,
    }

    impl RpcState {
        pub fn new() -> Self {
            let now = Instant::now();
            let started_at = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            let (tx, rx) = mpsc::sync_channel::<(String, String)>(1);
            let _ = std::thread::Builder::new()
                .name("discord-rpc".into())
                .spawn(move || ipc_worker(rx, started_at));
            Self {
                tx,
                last_poll: now - POLL_INTERVAL,
                last_sent: None,
                marker_cache: None,
            }
        }
    }

    fn ipc_worker(rx: mpsc::Receiver<(String, String)>, started_at: i64) {
        let mut client: Option<DiscordIpcClient> = None;
        let mut last_attempt = Instant::now() - RETRY_INTERVAL;
        let mut desired = None;
        let mut published = None;
        loop {
            let incoming = if client.is_none() && desired.is_some() {
                rx.recv_timeout(RETRY_INTERVAL.saturating_sub(last_attempt.elapsed()))
            } else {
                rx.recv().map_err(|_| mpsc::RecvTimeoutError::Disconnected)
            };
            match incoming {
                Ok(activity) => desired = Some(activity),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
            let Some((details, state)) = desired.as_ref() else {
                continue;
            };
            if client.is_none() {
                if last_attempt.elapsed() < RETRY_INTERVAL {
                    continue;
                }
                last_attempt = Instant::now();
                if let Ok(mut c) = DiscordIpcClient::new(APP_ID) {
                    if c.connect().is_ok() {
                        client = Some(c);
                    }
                }
            }
            if let Some(c) = client.as_mut() {
                let act = activity::Activity::new()
                    .details(details)
                    .state(state)
                    .timestamps(activity::Timestamps::new().start(started_at));
                if published.as_ref() != desired.as_ref() {
                    if c.set_activity(act).is_ok() {
                        published = desired.clone();
                    } else {
                        client = None;
                        last_attempt = Instant::now();
                        published = None;
                    }
                }
            }
        }
    }

    fn collect_world_markers(g: &fnv_game::Game<'_>, world_id: u32) -> Vec<(f32, f32, String)> {
        let placed = g.world.placed;
        let world_fid = FormId(world_id);
        placed
            .refs
            .iter()
            .filter(|(_, m)| {
                m.map_marker.is_some()
                    && m.cell.and_then(|c| placed.world_of(c)) == Some(world_fid)
            })
            .filter_map(|(id, m)| {
                let name = g
                    .gaps
                    .marker_names
                    .get(id)
                    .or_else(|| g.data.full_names.get(id))?;
                Some((m.pos[0], m.pos[1], name.clone()))
            })
            .collect()
    }

    fn nearest_cached_marker(markers: &[(f32, f32, String)], x: f32, y: f32) -> Option<String> {
        markers
            .iter()
            .min_by(|a, b| {
                let da = (a.0 - x).hypot(a.1 - y);
                let db = (b.0 - x).hypot(b.1 - y);
                da.total_cmp(&db)
            })
            .map(|m| m.2.clone())
    }

    pub fn format_presence(
        name: Option<&str>,
        level: Option<u32>,
        hp_pct: Option<u32>,
        caps: Option<u32>,
        weapon: Option<&str>,
        quest: Option<&str>,
        spot: Option<&str>,
        wasteland: Option<&str>,
    ) -> (String, String) {
        let Some(lvl) = level else {
            return ("In Menus".into(), "Fallout: New Vegas".into());
        };
        let who = name.filter(|s| !s.is_empty()).unwrap_or("Courier");
        let mut details = format!("{who} • Lv. {lvl}");
        if let Some(hp) = hp_pct {
            details.push_str(&format!(" • {hp}% HP"));
        }
        if let Some(c) = caps {
            details.push_str(&format!(" • {c} Caps"));
        }
        if let Some(w) = weapon.filter(|s| !s.is_empty()) {
            details.push_str(&format!(" • {w}"));
        }

        let spot = spot.filter(|s| !s.is_empty());
        let wasteland = wasteland.filter(|s| !s.is_empty());
        let place = match (spot, wasteland) {
            (Some(s), Some(w)) if !s.eq_ignore_ascii_case(w) => format!("{s} ({w})"),
            (Some(s), _) => s.to_string(),
            (None, Some(w)) => w.to_string(),
            (None, None) => "Mojave Wasteland".to_string(),
        };
        let state = match quest.filter(|s| !s.is_empty()) {
            Some(q) => format!("Quest: {q} • {place}"),
            None => place,
        };
        (details, state)
    }

    pub fn update(
        mut rpc: ResMut<RpcState>,
        mut script: Option<ResMut<nvf_play::script::ScriptState>>,
        mut sim: Option<ResMut<nvf_play::sim::SimState>>,
        pipboy_data: Option<Res<nvf_play::pipboy::data::DataState>>,
        streamer: Option<Res<crate::world::Streamer>>,
        world: Option<Res<crate::world::WorldData>>,
        cam: Query<&GlobalTransform, With<crate::fly::FlyCam>>,
    ) {
        if rpc.last_poll.elapsed() < POLL_INTERVAL {
            return;
        }
        rpc.last_poll = Instant::now();

        let (name, level, hp_pct, caps, weapon, quest, nearest) =
            match (script.as_mut().and_then(|s| s.rt.as_mut()), sim.as_deref_mut()) {
                (Some(rt), Some(sim)) => nvf_play::script::with_world(rt, sim, |rt| {
                    let g = &mut rt.game;
                    let name = g.player.name.clone();
                    let level = Some(g.player_level().max(1.0) as u32);
                    let (hp, max_hp) = g.health_now_and_full(FormId::PLAYER_REF);
                    let hp_pct = if max_hp > 0.0 {
                        Some(((hp / max_hp) * 100.0).clamp(0.0, 100.0).round() as u32)
                    } else {
                        None
                    };
                    let caps = g.world.item_count(FormId::PLAYER_REF, FormId(0x0000_000F)).ok().map(|n| n.max(0) as u32);
                    let weapon = g
                        .weapon_equipped(FormId::PLAYER_REF)
                        .map(|id| {
                            g.data
                                .full_names
                                .get(&id)
                                .cloned()
                                .filter(|s| !s.is_empty())
                                .unwrap_or_else(|| g.data.name(id))
                        })
                        .filter(|s| !s.is_empty());
                    let quest = nvf_play::pipboy::data::active_quest(pipboy_data.as_deref(), g)
                        .map(|id| {
                            g.data
                                .full_names
                                .get(&id)
                                .cloned()
                                .filter(|s| !s.is_empty())
                                .unwrap_or_else(|| g.data.name(id))
                        })
                        .filter(|s| !s.is_empty());
                    let nearest = match (streamer.as_ref(), world.as_ref(), cam.single().ok()) {
                        (Some(s), Some(w), Some(c)) if s.interior.is_none() => {
                            let pos = crate::world::bevy_to_game(c.translation());
                            let markers = match rpc.marker_cache.as_ref() {
                                Some((cached_id, list)) if *cached_id == w.world => list,
                                _ => {
                                    let list = collect_world_markers(g, w.world);
                                    &rpc.marker_cache.insert((w.world, list)).1
                                }
                            };
                            nearest_cached_marker(markers, pos.x, pos.y)
                        }
                        _ => None,
                    };
                    (name, level, hp_pct, caps, weapon, quest, nearest)
                }),
                _ => (None, None, None, None, None, None, None),
            };

        let (spot, wasteland) = match (streamer.as_ref(), world.as_ref(), cam.single().ok()) {
            (Some(s), Some(w), Some(c)) => {
                let ws = w
                    .index
                    .worldspaces
                    .get(&w.world)
                    .and_then(|ws| ws.name.as_deref().or(ws.edid.as_deref()));
                let pos = crate::world::bevy_to_game(c.translation());
                let spot = match s.interior {
                    Some(id) => w
                        .index
                        .cells
                        .get(&id)
                        .and_then(|cl| cl.name.as_deref().or(cl.edid.as_deref()))
                        .map(str::to_string),
                    None => w
                        .grid_cell(fnv_world::cell_of(pos.x, pos.y))
                        .and_then(|cl| cl.name.as_deref())
                        .filter(|n| !n.is_empty() && ws.map_or(true, |w| !n.eq_ignore_ascii_case(w)))
                        .map(str::to_string)
                        .or(nearest),
                };
                (spot, ws)
            }
            _ => (None, None),
        };

        let next = format_presence(
            name.as_deref(),
            level,
            hp_pct,
            caps,
            weapon.as_deref(),
            quest.as_deref(),
            spot.as_deref(),
            wasteland,
        );
        if rpc.last_sent.as_ref() == Some(&next) {
            return;
        }

        if rpc.tx.try_send(next.clone()).is_ok() {
            rpc.last_sent = Some(next);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::format_presence;

        #[test]
        fn formats_in_game_and_menus() {
            assert_eq!(
                format_presence(
                    Some("Sofia"),
                    Some(12),
                    Some(87),
                    Some(450),
                    Some("9mm Pistol"),
                    Some("Back in the Saddle"),
                    Some("Goodsprings"),
                    Some("Mojave Wasteland"),
                ),
                (
                    "Sofia • Lv. 12 • 87% HP • 450 Caps • 9mm Pistol".into(),
                    "Quest: Back in the Saddle • Goodsprings (Mojave Wasteland)".into(),
                )
            );
            assert_eq!(
                format_presence(
                    Some("Sofia"),
                    Some(20),
                    Some(100),
                    None,
                    None,
                    None,
                    Some("Megaton"),
                    Some("Capital Wasteland"),
                ),
                (
                    "Sofia • Lv. 20 • 100% HP".into(),
                    "Megaton (Capital Wasteland)".into(),
                )
            );
            assert_eq!(
                format_presence(None, None, None, None, None, None, None, None),
                ("In Menus".into(), "Fallout: New Vegas".into())
            );
        }
    }
}
