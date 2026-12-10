//! Sofia fork in-game Pause Menu → Settings → Cache panel.
use super::*;

pub(super) fn nav_cache_page(root: &mut ChildSpawnerCommands, d: &Drawn, f: &Faces, lb: ListBox) {
    let title_y = OPTIONS_TOP + 2.0 * OPTION_ROW;
    root.spawn(from_middle(lb.left, title_y, lb.width, OPTION_ROW))
        .with_children(|text| sm_text(text, &f.title, "Cache", 10.0, BASE, color(Shade::Bright)));
    let mut row = 2.0;
    if d.cache_entries.is_empty() {
        let size = d.cache_size_bytes as f64 / 1_000_000.0;
        root.spawn(from_middle(lb.left, title_y + row * OPTION_ROW, lb.width, OPTION_ROW)).with_children(|text| {
            sm_text(text, &f.entry, &format!("Navmesh: {size:.1} MB"), 10.0, BASE, color(Shade::Bright));
        });
        row += 1.0;
    } else {
        let total: u64 = d.cache_entries.iter().map(|(_, b)| *b).sum();
        let total_mb = total as f64 / 1_000_000.0;
        root.spawn(from_middle(lb.left, title_y + row * OPTION_ROW, lb.width, OPTION_ROW)).with_children(|text| {
            sm_text(text, &f.entry, &format!("Total on disk: {total_mb:.1} MB"), 10.0, BASE, color(Shade::Bright));
        });
        row += 1.0;
        for (label, bytes) in &d.cache_entries {
            let mb = *bytes as f64 / 1_000_000.0;
            root.spawn(from_middle(lb.left, title_y + row * OPTION_ROW, lb.width, OPTION_ROW)).with_children(|text| {
                sm_text(text, &f.entry, &format!("  {label}: {mb:.1} MB"), 10.0, BASE, color(Shade::Dim));
            });
            row += 1.0;
        }
    }
    row += 0.5;
    root.spawn(from_middle(lb.left, title_y + row * OPTION_ROW, lb.width, OPTION_ROW)).with_children(|text| {
        sm_text(text, &f.entry, &d.cache_status, 10.0, BASE, color(Shade::Bright));
    });
    row += 1.5;
    let actions: Vec<(NavmeshCacheAction, &str)> = if d.cache_busy {
        if d.cache_cancellable {
            vec![(NavmeshCacheAction::Cancel, "Cancel build")]
        } else {
            Vec::new()
        }
    } else {
        vec![(NavmeshCacheAction::Build, "Build Navmesh Cache"), (NavmeshCacheAction::Clear, "Clear Navmesh Cache")]
    };
    let width = (lb.width - 32.0).clamp(180.0, 360.0);
    let left = lb.left + (lb.width - width) / 2.0;
    for (i, (action, label)) in actions.into_iter().enumerate() {
        let y = title_y + (row + i as f32) * OPTION_ROW;
        root.spawn((Button, PauseButton::NavCacheAction(action), boxed(from_middle(left, y, width, OPTION_ROW), i == d.cache_selected)))
            .with_children(|text| sm_text(text, &f.entry, label, 10.0, BASE, color(Shade::Bright)));
    }
}

