//! Persistent, rebuildable cache of cooked Rapier triangle meshes.

use rapier3d::prelude::SharedShape;
use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

const FORMAT_VERSION: i64 = 1;
const MAX_ENTRY_BYTES: i64 = 16 * 1024 * 1024;
const MAX_TOTAL_BYTES: i64 = 256 * 1024 * 1024;

pub struct CookedShapeCache {
    connection: Mutex<Connection>,
    maintenance_writes: AtomicU64,
}

impl CookedShapeCache {
    /// Opens NVForever-owned cache storage. The caller chooses the cache directory.
    pub fn open(path: &Path) -> Result<CookedShapeCache, String> {
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        }
        let connection = Connection::open(path).map_err(|e| e.to_string())?;
        connection
            .busy_timeout(std::time::Duration::from_secs(5))
            .map_err(|e| e.to_string())?;
        connection
            .pragma_update(None, "auto_vacuum", "INCREMENTAL")
            .map_err(|e| e.to_string())?;
        connection
            .pragma_update(None, "journal_mode", "WAL")
            .map_err(|e| e.to_string())?;
        connection
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS cooked_shape (
                cache_key BLOB PRIMARY KEY,
                format_version INTEGER NOT NULL,
                payload BLOB NOT NULL,
                checksum BLOB NOT NULL
            );",
            )
            .map_err(|e| e.to_string())?;
        Ok(CookedShapeCache {
            connection: Mutex::new(connection),
            maintenance_writes: AtomicU64::new(0),
        })
    }

    /// Returns only a valid cooked triangle mesh; invalid cache entries are discarded.
    pub fn load(&self, key: &[u8; 32]) -> Result<Option<SharedShape>, String> {
        let connection = self.connection.lock().unwrap_or_else(|e| e.into_inner());
        let header = connection
            .query_row(
                "SELECT format_version, length(payload) FROM cooked_shape WHERE cache_key = ?1",
                [key.as_slice()],
                |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)),
            )
            .optional()
            .map_err(|e| e.to_string())?;
        let Some((version, length)) = header else {
            return Ok(None);
        };
        if version != FORMAT_VERSION || !(1..=MAX_ENTRY_BYTES).contains(&length) {
            self.remove(&connection, key)?;
            return Ok(None);
        }
        let (payload, checksum): (Vec<u8>, Vec<u8>) = connection
            .query_row(
                "SELECT payload, checksum FROM cooked_shape WHERE cache_key = ?1",
                [key.as_slice()],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .map_err(|e| e.to_string())?;
        if fnv_util::sha256::digest(&payload).as_slice() != checksum.as_slice() {
            tracing::warn!("physics cooked-shape cache checksum mismatch; rebuilding entry");
            self.remove(&connection, key)?;
            return Ok(None);
        }
        let shape: SharedShape = match postcard::from_bytes(&payload) {
            Ok(shape) => shape,
            Err(error) => {
                tracing::warn!("physics cooked-shape cache entry is invalid ({error}); rebuilding");
                self.remove(&connection, key)?;
                return Ok(None);
            }
        };
        if shape.as_trimesh().is_none() {
            tracing::warn!("physics cooked-shape cache entry is not a triangle mesh; rebuilding");
            self.remove(&connection, key)?;
            return Ok(None);
        }
        Ok(Some(shape))
    }

    /// Stores the serialized BVH on the cell-preparation worker, never on the game thread.
    /// Returns `false` when the shape exceeds the per-entry size limit.
    pub fn store(&self, key: &[u8; 32], shape: &SharedShape) -> Result<bool, String> {
        if shape.as_trimesh().is_none() {
            return Ok(false);
        }
        let payload =
            postcard::to_allocvec(shape).map_err(|e| format!("cannot encode cooked shape: {e}"))?;
        if payload.len() as i64 > MAX_ENTRY_BYTES {
            return Ok(false);
        }
        let checksum = fnv_util::sha256::digest(&payload);
        let mut connection = self.connection.lock().unwrap_or_else(|e| e.into_inner());
        let tx = connection.transaction().map_err(|e| e.to_string())?;
        tx.execute(
            "DELETE FROM cooked_shape WHERE cache_key = ?1",
            [key.as_slice()],
        )
        .map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO cooked_shape (cache_key, format_version, payload, checksum)
             VALUES (?1, ?2, ?3, ?4)",
            params![key.as_slice(), FORMAT_VERSION, payload, checksum.as_slice()],
        )
        .map_err(|e| e.to_string())?;
        let mut total: i64 = tx
            .query_row(
                "SELECT COALESCE(SUM(length(payload)), 0) FROM cooked_shape",
                [],
                |row| row.get(0),
            )
            .map_err(|e| e.to_string())?;
        while total > MAX_TOTAL_BYTES {
            let oldest: Option<(Vec<u8>, i64)> = tx
                .query_row(
                    "SELECT cache_key, length(payload) FROM cooked_shape ORDER BY rowid LIMIT 1",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .optional()
                .map_err(|e| e.to_string())?;
            let Some((old_key, old_size)) = oldest else {
                break;
            };
            tx.execute("DELETE FROM cooked_shape WHERE cache_key = ?1", [old_key])
                .map_err(|e| e.to_string())?;
            total -= old_size;
        }
        tx.commit().map_err(|e| e.to_string())?;
        let writes = self.maintenance_writes.fetch_add(1, Ordering::Relaxed);
        if writes % 64 == 63 {
            connection
                .execute_batch("PRAGMA incremental_vacuum(256); PRAGMA wal_checkpoint(PASSIVE);")
                .map_err(|e| e.to_string())?;
        }
        Ok(true)
    }

    fn remove(&self, connection: &Connection, key: &[u8; 32]) -> Result<(), String> {
        connection
            .execute(
                "DELETE FROM cooked_shape WHERE cache_key = ?1",
                [key.as_slice()],
            )
            .map_err(|e| e.to_string())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rapier3d::math::Vector;

    fn mesh() -> SharedShape {
        SharedShape::trimesh(
            vec![
                Vector::new(0.0, 0.0, 0.0),
                Vector::new(1.0, 0.0, 0.0),
                Vector::new(0.0, 1.0, 0.0),
            ],
            vec![[0, 1, 2]],
        )
        .unwrap()
    }

    #[test]
    fn cooked_mesh_round_trip_preserves_geometry_and_reuses_the_entry() {
        let cache = CookedShapeCache::open(Path::new(":memory:")).unwrap();
        let key = [7; 32];
        let original = mesh();
        assert!(cache.store(&key, &original).unwrap());
        let loaded = cache.load(&key).unwrap().unwrap();
        assert_eq!(loaded.compute_local_aabb(), original.compute_local_aabb());
        assert_eq!(loaded.as_trimesh().unwrap().num_triangles(), 1);
        assert_eq!(
            loaded.compute_local_aabb(),
            cache.load(&key).unwrap().unwrap().compute_local_aabb()
        );
    }

    #[test]
    fn corrupt_cooked_mesh_is_removed_and_reported_as_a_cache_miss() {
        let cache = CookedShapeCache::open(Path::new(":memory:")).unwrap();
        let key = [9; 32];
        cache.store(&key, &mesh()).unwrap();
        let connection = cache.connection.lock().unwrap_or_else(|e| e.into_inner());
        connection
            .execute(
                "UPDATE cooked_shape SET payload = x'00' WHERE cache_key = ?1",
                [key.as_slice()],
            )
            .unwrap();
        drop(connection);
        assert!(cache.load(&key).unwrap().is_none());
        assert!(cache.load(&key).unwrap().is_none());
    }
}
