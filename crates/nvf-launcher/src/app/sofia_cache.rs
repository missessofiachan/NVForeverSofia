//! Sofia fork launcher Disk Caches UI and background navmesh cache tasks.
use super::*;

impl App {
    pub(super) fn start_nav_cache_build(&mut self, ctx: &egui::Context) {
        if self.nav_cache_task.is_some() {
            return;
        }
        if self.page_unsaved() {
            self.nav_cache_message = Some(("Save or apply the Mods page changes before building the cache.".into(), true));
            return;
        }
        let Some(game) = self.game() else {
            self.nav_cache_message = Some(("Set and save a valid Fallout: New Vegas folder first.".into(), true));
            return;
        };
        let Some(home) = self.home.clone() else {
            self.nav_cache_message = Some(("No NVForever home folder is available.".into(), true));
            return;
        };
        let names = match self.nav_cache_plugins() {
            Ok(names) => names,
            Err(error) => {
                self.nav_cache_message = Some((error, true));
                return;
            }
        };
        let cache = home.cache().join("navmesh.sqlite");
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = channel();
        let worker_tx = tx.clone();
        let worker_cancel = cancel.clone();
        let repaint = ctx.clone();
        let worker = std::thread::Builder::new().name("nvforever-nav-cache".into()).spawn(move || {
            let result = run_nav_cache_build(game, home, names, cache, worker_cancel, worker_tx);
            let _ = tx.send(NavCacheEvent::Finished(result));
            repaint.request_repaint();
        });
        match worker {
            Ok(_) => {
                self.nav_cache_task = Some(NavCacheTask { rx, cancel: Some(cancel), started: std::time::Instant::now() });
                self.nav_cache_message = Some(("Starting navmesh cache build…".into(), false));
            }
            Err(error) => self.nav_cache_message = Some((format!("Could not start navmesh cache build: {error}"), true)),
        }
    }

    pub(super) fn start_nav_cache_clear(&mut self, ctx: &egui::Context) {
        if self.nav_cache_task.is_some() {
            return;
        }
        let Some(home) = self.home.clone() else {
            self.nav_cache_message = Some(("No NVForever home folder is available.".into(), true));
            return;
        };
        let cache = home.cache().join("navmesh.sqlite");
        let (tx, rx) = channel();
        let repaint = ctx.clone();
        let worker = std::thread::Builder::new().name("nvforever-nav-cache-clear".into()).spawn(move || {
            let result = fnv_nav::cache::clear(&cache).map(|()| NavCacheOutcome::Cleared);
            let _ = tx.send(NavCacheEvent::Finished(result));
            repaint.request_repaint();
        });
        match worker {
            Ok(_) => {
                self.nav_cache_task = Some(NavCacheTask { rx, cancel: None, started: std::time::Instant::now() });
                self.nav_cache_message = Some(("Clearing navmesh cache…".into(), false));
            }
            Err(error) => self.nav_cache_message = Some((format!("Could not start cache clear: {error}"), true)),
        }
    }

    pub(super) fn cancel_nav_cache(&mut self) {
        if let Some(task) = self.nav_cache_task.as_mut() {
            if let Some(cancel) = task.cancel.take() {
                cancel.store(true, Ordering::Relaxed);
                self.nav_cache_message = Some(("Cancelling navmesh cache build…".into(), false));
            }
        }
    }

    pub(super) fn poll_nav_cache(&mut self, ctx: &egui::Context) {
        let events: Vec<NavCacheEvent> = self.nav_cache_task.as_ref().map(|task| task.rx.try_iter().collect()).unwrap_or_default();
        for event in events {
            match event {
                NavCacheEvent::Progress(status) => self.nav_cache_message = Some((status, false)),
                NavCacheEvent::Finished(result) => {
                    self.nav_cache_task = None;
                    let message = match result {
                        Ok(NavCacheOutcome::Built { skipped }) if skipped > 0 => {
                            format!("Navmesh cache built; the game would skip {skipped} unloadable plugin(s).")
                        }
                        Ok(NavCacheOutcome::Built { .. }) => "Navmesh cache built.".into(),
                        Ok(NavCacheOutcome::Cleared) => "Navmesh cache cleared.".into(),
                        Ok(NavCacheOutcome::Cancelled) => "Cache build cancelled; the existing cache was kept.".into(),
                        Err(error) => format!("Navmesh cache operation failed: {error}"),
                    };
                    let failed = message.contains("failed:");
                    self.nav_cache_message = Some((message, failed));
                    if let Some(home) = &self.home {
                        if let Err(error) = fnv_nav::cache::size(&home.cache().join("navmesh.sqlite")) {
                            self.nav_cache_message = Some((format!("{} Cache size could not be read: {error}", self.nav_cache_message.as_ref().map_or("", |(m, _)| m)), true));
                        }
                    }
                }
            }
        }
        if self.nav_cache_task.is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    pub(super) fn nav_cache_page(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        ui.label(RichText::new("CACHE").small().strong().color(theme::p().gold_text));
        card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label("Disk caches stored by NVForever. Prebuilding the navmesh cache can shorten navmesh startup; other caches are populated automatically during play.");
            let busy = self.nav_cache_task.is_some();
            let mut clear_other: Option<fnv_install::CacheKind> = None;
            let mut nav_size = 0u64;
            match self.home.as_ref() {
                Some(home) => {
                    let entries = home.cache_entries();
                    let total: u64 = entries.iter().map(|(_, s)| *s).sum();
                    ui.label(format!("Total cache on disk: {}", megabytes(total)));
                    for (kind, size) in entries {
                        if kind == fnv_install::CacheKind::Navmesh {
                            nav_size = size;
                        }
                        ui.horizontal(|ui| {
                            ui.label(format!("{}: {}", kind.label(), megabytes(size)));
                            if kind != fnv_install::CacheKind::Navmesh
                                && size > 0
                                && ui.add_enabled(!busy, egui::Button::new("Clear")).clicked()
                            {
                                clear_other = Some(kind);
                            }
                        });
                    }
                }
                None => {
                    ui.label(RichText::new("Cache folder unavailable.").color(theme::p().bad));
                }
            }
            if let Some(kind) = clear_other {
                if let Some(home) = self.home.as_ref() {
                    match home.clear_cache(kind) {
                        Ok(()) => self.nav_cache_message = Some((format!("{} cache cleared.", kind.label()), false)),
                        Err(error) => self.nav_cache_message = Some((format!("Could not clear {} cache: {error}", kind.label()), true)),
                    }
                }
            }
            if self.page_unsaved() {
                ui.label(RichText::new("Save or apply load-order changes before building.").small().color(theme::p().weak));
            }
            let can_build = !busy && !self.page_unsaved() && self.game().is_some();
            let can_clear = !busy && nav_size > 0;
            let can_cancel = self.nav_cache_task.as_ref().is_some_and(|task| task.cancel.is_some());
            let mut build = false;
            let mut clear = false;
            let mut cancel = false;
            ui.horizontal(|ui| {
                if ui.add_enabled(can_build, egui::Button::new("Build Navmesh Cache")).clicked() {
                    build = true;
                }
                if ui.add_enabled(can_clear, egui::Button::new("Clear Navmesh Cache")).clicked() {
                    clear = true;
                }
                if can_cancel && ui.button("Cancel").clicked() {
                    cancel = true;
                }
            });
            if busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    let elapsed = self.nav_cache_task.as_ref().map_or(0.0, |task| task.started.elapsed().as_secs_f32());
                    ui.label(format!("{} ({elapsed:.0}s)", self.nav_cache_message.as_ref().map_or("Working…", |(m, _)| m)));
                });
            } else if let Some((message, failed)) = &self.nav_cache_message {
                ui.label(RichText::new(message).color(if *failed { theme::p().bad } else { theme::p().good }));
            }
            if build {
                self.start_nav_cache_build(ui.ctx());
            }
            if clear {
                self.start_nav_cache_clear(ui.ctx());
            }
            if cancel {
                self.cancel_nav_cache();
            }
        });
    }

}
