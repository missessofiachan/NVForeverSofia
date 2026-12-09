//! A rebuildable SQLite cache of the load order's assembled nav graph.

use crate::{NavGraph, NavRecords};
use fnv_esm::{LoadOrder, Schema};
use fnv_util::sha256::Stream;
use fnv_world::WorldIndex;
use rusqlite::{params, Connection, OptionalExtension};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

const FORMAT_VERSION: i64 = 1;
const MAX_GRAPH_BYTES: i64 = 512 * 1024 * 1024;
const GRAPH_CACHE_ID: &[u8] = b"nvforever-nav-graph-v1";

/// Result of reading or rebuilding a graph with a cache.
pub struct CachedGraph {
    pub graph: NavGraph,
    pub hit: bool,
    pub warning: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuildStage {
    ReadingRecords,
    BuildingGraph,
    WritingCache,
}

/// A stable key for the ordered plugin sources. Bump `GRAPH_CACHE_ID` when graph
/// construction changes in a way that makes old serialized graphs incompatible.
pub fn key(lo: &LoadOrder) -> String {
    let mut hash = Stream::new();
    hash.update(GRAPH_CACHE_ID);
    for plugin in lo.plugins {
        hash.update(&(plugin.name.len() as u64).to_le_bytes());
        hash.update(plugin.name.as_bytes());
        if let Some((path, size, modified)) = plugin.cache_identity() {
            hash.update(&[1]);
            let path = path.to_string_lossy();
            hash.update(&(path.len() as u64).to_le_bytes());
            hash.update(path.as_bytes());
            hash.update(&size.to_le_bytes());
            if let Some(modified) = modified {
                hash.update(&[1]);
                hash.update(&modified.to_le_bytes());
            } else {
                hash.update(&[0]);
            }
        } else {
            hash.update(&[0]);
            hash.update(&plugin.fingerprint());
        }
    }
    fnv_util::sha256::hex(&hash.finish())
}

/// Load a matching graph, or build and store it. Cache errors are reported in `warning`
/// while leaving the game able to build and use the graph normally.
pub fn load_or_build(path: &Path, lo: &LoadOrder, schema: &Schema, ix: &WorldIndex) -> CachedGraph {
    let cache_key = key(lo);
    let mut warning = None;
    match load(path, &cache_key) {
        Ok(Some(graph)) => {
            return CachedGraph {
                graph,
                hit: true,
                warning: None,
            };
        }
        Ok(None) => {}
        Err(e) => warning = Some(format!("nav cache read failed: {e}")),
    }

    let records = NavRecords::read(lo);
    let graph = NavGraph::build(lo, schema, ix, &records);
    if let Err(e) = store(path, &cache_key, &graph) {
        let next = format!("nav cache write failed: {e}");
        warning = Some(warning.map_or(next.clone(), |prev| format!("{prev}; {next}")));
    }
    CachedGraph {
        graph,
        hit: false,
        warning,
    }
}

/// Build and persist the graph for offline pre-generation.
pub fn prebuild(
    path: &Path,
    lo: &LoadOrder,
    schema: &Schema,
    ix: &WorldIndex,
) -> Result<NavGraph, String> {
    prebuild_cancellable(path, lo, schema, ix, &AtomicBool::new(false))?
        .ok_or_else(|| "nav cache build cancelled".into())
}

/// Build and persist the graph unless cancellation is requested before the SQLite write.
/// Graph construction itself is not interruptible; cancelling during it discards the result.
pub fn prebuild_cancellable(
    path: &Path,
    lo: &LoadOrder,
    schema: &Schema,
    ix: &WorldIndex,
    cancel: &AtomicBool,
) -> Result<Option<NavGraph>, String> {
    prebuild_cancellable_with_progress(path, lo, schema, ix, cancel, |_| {})
}

/// Cancellable prebuild with stage updates for user-facing progress.
pub fn prebuild_cancellable_with_progress(
    path: &Path,
    lo: &LoadOrder,
    schema: &Schema,
    ix: &WorldIndex,
    cancel: &AtomicBool,
    mut progress: impl FnMut(BuildStage),
) -> Result<Option<NavGraph>, String> {
    if cancel.load(Ordering::Relaxed) {
        return Ok(None);
    }
    progress(BuildStage::ReadingRecords);
    let records = NavRecords::read(lo);
    if cancel.load(Ordering::Relaxed) {
        return Ok(None);
    }
    progress(BuildStage::BuildingGraph);
    let graph = NavGraph::build(lo, schema, ix, &records);
    if cancel.load(Ordering::Relaxed) {
        return Ok(None);
    }
    progress(BuildStage::WritingCache);
    if cancel.load(Ordering::Relaxed) {
        return Ok(None);
    }
    store_cancellable(path, &key(lo), &graph, cancel)?;
    if cancel.load(Ordering::Relaxed) {
        return Ok(None);
    }
    Ok(Some(graph))
}

/// Total bytes currently occupied by the database and SQLite sidecars.
pub fn size(path: &Path) -> Result<u64, String> {
    [
        path.to_path_buf(),
        sidecar(path, "-wal"),
        sidecar(path, "-shm"),
    ]
    .into_iter()
    .try_fold(0u64, |total, file| match std::fs::metadata(&file) {
        Ok(metadata) => total
            .checked_add(metadata.len())
            .ok_or_else(|| format!("{}: cache size overflow", file.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(total),
        Err(error) => Err(format!("{}: {error}", file.display())),
    })
}

/// Remove every cached graph without unlinking a database that another process may have open.
pub fn clear(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    if !path.is_file() {
        return Err(format!("{} is not a cache file", path.display()));
    }
    let mut connection = Connection::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    connection
        .busy_timeout(std::time::Duration::from_secs(5))
        .map_err(|e| e.to_string())?;
    connection
        .pragma_update(None, "journal_mode", "WAL")
        .map_err(|e| e.to_string())?;
    let tx = connection.transaction().map_err(|e| e.to_string())?;
    let has_table: bool = tx
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'nav_graph')",
            [],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    if has_table {
        tx.execute("DELETE FROM nav_graph", [])
            .map_err(|e| e.to_string())?;
    }
    tx.commit().map_err(|e| e.to_string())?;
    connection
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM;")
        .map_err(|e| e.to_string())
}

fn sidecar(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

fn load(path: &Path, cache_key: &str) -> Result<Option<NavGraph>, String> {
    if !path.is_file() {
        return Ok(None);
    }
    let mut connection = Connection::open(path).map_err(|e| e.to_string())?;
    let tx = connection.transaction().map_err(|e| e.to_string())?;
    let row = tx
        .query_row(
            "SELECT format_version, length(payload) FROM nav_graph WHERE cache_key = ?1",
            [cache_key],
            |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?)),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    let Some((version, len)) = row else {
        return Ok(None);
    };
    if version != FORMAT_VERSION {
        return Ok(None);
    }
    if !(0..=MAX_GRAPH_BYTES).contains(&len) {
        return Err(format!(
            "cached graph is {len} bytes (limit {MAX_GRAPH_BYTES})"
        ));
    }
    let (bytes, checksum): (Vec<u8>, Vec<u8>) = tx
        .query_row(
            "SELECT payload, checksum FROM nav_graph WHERE cache_key = ?1",
            [cache_key],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|e| e.to_string())?;
    if fnv_util::sha256::digest(&bytes).as_slice() != checksum {
        return Err("cached graph checksum mismatch".into());
    }
    postcard::from_bytes(&bytes)
        .map(Some)
        .map_err(|e| format!("invalid cached graph: {e}"))
}

fn store(path: &Path, cache_key: &str, graph: &NavGraph) -> Result<(), String> {
    store_cancellable(path, cache_key, graph, &AtomicBool::new(false))
}

fn store_cancellable(
    path: &Path,
    cache_key: &str,
    graph: &NavGraph,
    cancel: &AtomicBool,
) -> Result<(), String> {
    let bytes = postcard::to_allocvec(graph).map_err(|e| format!("cannot encode graph: {e}"))?;
    if bytes.len() as i64 > MAX_GRAPH_BYTES {
        return Err(format!(
            "graph is {} bytes (limit {MAX_GRAPH_BYTES})",
            bytes.len()
        ));
    }
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    if cancel.load(Ordering::Relaxed) {
        return Ok(());
    }
    let mut connection = Connection::open(path).map_err(|e| e.to_string())?;
    connection
        .busy_timeout(std::time::Duration::from_secs(5))
        .map_err(|e| e.to_string())?;
    connection
        .pragma_update(None, "journal_mode", "WAL")
        .map_err(|e| e.to_string())?;
    let tx = connection.transaction().map_err(|e| e.to_string())?;
    let checksum = fnv_util::sha256::digest(&bytes);
    if cancel.load(Ordering::Relaxed) {
        return Ok(());
    }
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS nav_graph (
            cache_key TEXT PRIMARY KEY,
            format_version INTEGER NOT NULL,
            payload BLOB NOT NULL,
            checksum BLOB NOT NULL
        );",
    )
    .map_err(|e| e.to_string())?;
    if cancel.load(Ordering::Relaxed) {
        return Ok(());
    }
    tx.execute(
        "INSERT INTO nav_graph (cache_key, format_version, payload, checksum)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(cache_key) DO UPDATE SET
           format_version = excluded.format_version,
           payload = excluded.payload,
           checksum = excluded.checksum",
        params![cache_key, FORMAT_VERSION, bytes, checksum.as_slice()],
    )
    .map_err(|e| e.to_string())?;
    if cancel.load(Ordering::Relaxed) {
        return Ok(());
    }
    tx.commit().map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{NavMeshRecord, Triangle};
    use crate::Space;
    use fnv_esm::{
        raw::{write_subrecords, Subrecord},
        Plugin,
    };

    fn plugin(name: &str, author: &[u8]) -> Plugin {
        let payload = write_subrecords(&[
            Subrecord {
                sig: *b"HEDR",
                data: vec![0; 12],
                extended: false,
            },
            Subrecord {
                sig: *b"CNAM",
                data: author.to_vec(),
                extended: false,
            },
        ]);
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"TES4");
        bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(&0u32.to_le_bytes());
        bytes.extend_from_slice(&[0; 8]);
        bytes.extend_from_slice(&payload);
        Plugin::parse(&bytes, name.to_string()).unwrap()
    }

    #[test]
    fn sqlite_graph_round_trip_preserves_graph_data_and_key_miss() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nav.sqlite");
        let mesh = NavMeshRecord {
            form_id: 0x1234,
            vertices: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            triangles: vec![Triangle {
                v: [0, 1, 2],
                edges: [-1; 3],
                flags: 0,
                cover: 0,
            }],
            ..Default::default()
        };
        let graph = NavGraph::assemble(&[(&mesh, Some(0x5678), Some(Space::World(0x9abc)))]);
        let cache_key = "load-order-a";
        store(&path, cache_key, &graph).unwrap();
        let loaded = load(&path, cache_key).unwrap().unwrap();
        assert_eq!(loaded.meshes.len(), 1);
        assert_eq!(loaded.meshes[0].form_id, 0x1234);
        assert_eq!(loaded.tris.len(), 1);
        assert_eq!(loaded.vertices.len(), 3);
        assert!(load(&path, "different-load-order").unwrap().is_none());
    }

    #[test]
    fn cancelled_store_does_not_commit_graph() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nav.sqlite");
        let graph = NavGraph::assemble(&[]);
        let cancel = AtomicBool::new(true);
        store_cancellable(&path, "cancelled", &graph, &cancel).unwrap();
        assert!(!path.exists());
    }

    #[test]
    fn changed_plugin_order_or_content_misses_and_rebuilds() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nav.sqlite");
        let schema = Schema::default();
        let index = WorldIndex::default();

        let plugins = vec![
            plugin("FalloutNV.esm", b"base\0"),
            plugin("Patch.esp", b"patch\0"),
        ];
        let load_order = LoadOrder::new(&plugins).unwrap();
        assert!(!load_or_build(&path, &load_order, &schema, &index).hit);
        assert!(load_or_build(&path, &load_order, &schema, &index).hit);

        let reordered = vec![
            plugin("Patch.esp", b"patch\0"),
            plugin("FalloutNV.esm", b"base\0"),
        ];
        let reordered = LoadOrder::new(&reordered).unwrap();
        assert!(!load_or_build(&path, &reordered, &schema, &index).hit);
        assert!(load_or_build(&path, &reordered, &schema, &index).hit);

        let changed = vec![
            plugin("FalloutNV.esm", b"changed\0"),
            plugin("Patch.esp", b"patch\0"),
        ];
        let changed = LoadOrder::new(&changed).unwrap();
        assert!(!load_or_build(&path, &changed, &schema, &index).hit);
        assert!(load_or_build(&path, &changed, &schema, &index).hit);
    }

    #[test]
    fn cancellation_during_graph_build_keeps_the_existing_cache() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nav.sqlite");
        store(&path, "existing", &NavGraph::default()).unwrap();

        let plugins = vec![plugin("FalloutNV.esm", b"base\0")];
        let load_order = LoadOrder::new(&plugins).unwrap();
        let schema = Schema::default();
        let index = WorldIndex::default();
        let cancel = AtomicBool::new(false);
        let result = prebuild_cancellable_with_progress(&path, &load_order, &schema, &index, &cancel, |stage| {
            if stage == BuildStage::BuildingGraph {
                cancel.store(true, Ordering::Relaxed);
            }
        })
        .unwrap();

        assert!(result.is_none());
        assert!(load(&path, "existing").unwrap().is_some());
        assert!(load(&path, &key(&load_order)).unwrap().is_none());
    }

    #[test]
    fn clear_removes_cached_graphs_transactionally() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nav.sqlite");
        let graph = NavGraph::default();
        store(&path, "key", &graph).unwrap();
        assert!(size(&path).unwrap() > 0);

        clear(&path).unwrap();

        assert!(load(&path, "key").unwrap().is_none());
    }

    #[test]
    fn malformed_cache_is_reported() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nav.sqlite");
        let connection = Connection::open(&path).unwrap();
        connection
            .execute_batch(
                "CREATE TABLE nav_graph (
                    cache_key TEXT PRIMARY KEY,
                    format_version INTEGER NOT NULL,
                    payload BLOB NOT NULL,
                    checksum BLOB NOT NULL
                );",
            )
            .unwrap();
        let payload = [0xff];
        let checksum = fnv_util::sha256::digest(&payload);
        connection
            .execute(
                "INSERT INTO nav_graph VALUES ('bad', 1, ?1, ?2)",
                params![payload.as_slice(), checksum.as_slice()],
            )
            .unwrap();
        assert!(load(&path, "bad")
            .unwrap_err()
            .contains("invalid cached graph"));
        connection
            .execute(
                "UPDATE nav_graph SET checksum = X'00' WHERE cache_key = 'bad'",
                [],
            )
            .unwrap();
        assert!(load(&path, "bad")
            .unwrap_err()
            .contains("checksum mismatch"));
    }
}
