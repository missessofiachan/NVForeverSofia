use crate::raw::{
    GROUP_HEADER_SIZE, Group, GroupHeader, Node, RECORD_HEADER_SIZE, Record, RecordHeader,
};
use bytes::Bytes;
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::UNIX_EPOCH;

pub(crate) const ESM_CACHE_VERSION: u32 = 1;
pub(crate) const MIN_PLUGIN_BYTES: u64 = 256 * 1024;
const MAX_ENTRY_BYTES: u64 = 256 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 1024 * 1024 * 1024;
const FNV_OFFSET: u64 = 0xcbf29ce484222325;
const FNV_PRIME: u64 = 0x100000001b3;
static TEMP_ID: AtomicU64 = AtomicU64::new(0);

#[derive(Serialize, Deserialize)]
struct CacheFile {
    version: u32,
    source_path: Vec<u8>,
    file_size: u64,
    modified_ns: Option<u128>,
    nodes: Vec<CachedNode>,
}

#[derive(Serialize, Deserialize)]
enum CachedNode {
    Record {
        sig: [u8; 4],
        data_size: u32,
        flags: u32,
        form_id: u32,
        vc_info: u32,
        form_version: u16,
        vc_info2: u16,
        offset: u64,
    },
    Group {
        size: u32,
        label: [u8; 4],
        group_type: i32,
        stamp: u16,
        unknown1: u16,
        version: u16,
        unknown2: u16,
        offset: u64,
        children: Vec<CachedNode>,
    },
}

impl From<&Node> for CachedNode {
    fn from(node: &Node) -> Self {
        match node {
            Node::Record(record) => CachedNode::Record {
                sig: record.header.sig,
                data_size: record.header.data_size,
                flags: record.header.flags,
                form_id: record.header.form_id,
                vc_info: record.header.vc_info,
                form_version: record.header.form_version,
                vc_info2: record.header.vc_info2,
                offset: record.offset,
            },
            Node::Group(group) => CachedNode::Group {
                size: group.header.size,
                label: group.header.label,
                group_type: group.header.group_type,
                stamp: group.header.stamp,
                unknown1: group.header.unknown1,
                version: group.header.version,
                unknown2: group.header.unknown2,
                offset: group.offset,
                children: group.children.iter().map(CachedNode::from).collect(),
            },
        }
    }
}

pub(crate) fn load(
    dir: &Path,
    source: &Path,
    file_size: u64,
    modified_ns: Option<u128>,
    data: &Bytes,
) -> Option<Vec<Node>> {
    if file_size != data.len() as u64 {
        return None;
    }
    let path = entry_path(dir, source, file_size, modified_ns, ESM_CACHE_VERSION);
    let length = std::fs::metadata(&path).ok()?.len();
    if length > MAX_ENTRY_BYTES {
        let _ = std::fs::remove_file(path);
        return None;
    }
    let bytes = std::fs::read(&path).ok()?;
    let entry: CacheFile = match postcard::from_bytes(&bytes) {
        Ok(entry) => entry,
        Err(_) => {
            let _ = std::fs::remove_file(path);
            return None;
        }
    };
    if entry.version != ESM_CACHE_VERSION
        || entry.source_path != source.as_os_str().as_encoded_bytes()
        || entry.file_size != file_size
        || entry.modified_ns != modified_ns
    {
        let _ = std::fs::remove_file(path);
        return None;
    }
    match decode_nodes(&entry.nodes, data, 0, data.len(), 0) {
        Ok(nodes) => Some(nodes),
        Err(()) => {
            let _ = std::fs::remove_file(path);
            None
        }
    }
}

pub(crate) fn store(
    dir: &Path,
    source: &Path,
    file_size: u64,
    modified_ns: Option<u128>,
    nodes: &[Node],
) -> Result<bool, String> {
    let entry = CacheFile {
        version: ESM_CACHE_VERSION,
        source_path: source.as_os_str().as_encoded_bytes().to_vec(),
        file_size,
        modified_ns,
        nodes: nodes.iter().map(CachedNode::from).collect(),
    };
    let bytes = postcard::to_allocvec(&entry)
        .map_err(|error| format!("cannot encode ESM index: {error}"))?;
    if bytes.len() as u64 > MAX_ENTRY_BYTES {
        return Ok(false);
    }
    std::fs::create_dir_all(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let path = entry_path(dir, source, file_size, modified_ns, ESM_CACHE_VERSION);
    let id = TEMP_ID.fetch_add(1, Ordering::Relaxed);
    let temporary = dir.join(format!(
        ".{:016x}.{}.{}.tmp",
        cache_key(source, file_size, modified_ns, ESM_CACHE_VERSION),
        std::process::id(),
        id
    ));
    let result = (|| {
        use std::io::Write;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temporary, &path)?;
        Ok::<_, std::io::Error>(())
    })();
    if let Err(error) = result {
        let _ = std::fs::remove_file(temporary);
        return Err(format!("{}: {error}", path.display()));
    }
    prune(dir)?;
    Ok(true)
}

fn decode_nodes(
    nodes: &[CachedNode],
    data: &Bytes,
    start: usize,
    end: usize,
    depth: usize,
) -> Result<Vec<Node>, ()> {
    if depth > 16 {
        return Err(());
    }
    let mut position = start;
    let mut decoded = Vec::with_capacity(nodes.len());
    for node in nodes {
        match node {
            CachedNode::Record {
                sig,
                data_size,
                flags,
                form_id,
                vc_info,
                form_version,
                vc_info2,
                offset,
            } => {
                let offset = usize::try_from(*offset).map_err(|_| ())?;
                if offset != position {
                    return Err(());
                }
                let header_end = offset.checked_add(RECORD_HEADER_SIZE).ok_or(())?;
                let record_end = header_end.checked_add(*data_size as usize).ok_or(())?;
                if record_end > end {
                    return Err(());
                }
                let header = RecordHeader {
                    sig: *sig,
                    data_size: *data_size,
                    flags: *flags,
                    form_id: *form_id,
                    vc_info: *vc_info,
                    form_version: *form_version,
                    vc_info2: *vc_info2,
                };
                if !record_header_matches(data, offset, &header) {
                    return Err(());
                }
                decoded.push(Node::Record(Record {
                    header,
                    raw: data.slice(header_end..record_end),
                    offset: offset as u64,
                }));
                position = record_end;
            }
            CachedNode::Group {
                size,
                label,
                group_type,
                stamp,
                unknown1,
                version,
                unknown2,
                offset,
                children,
            } => {
                let offset = usize::try_from(*offset).map_err(|_| ())?;
                if offset != position || (*size as usize) < GROUP_HEADER_SIZE {
                    return Err(());
                }
                let group_end = offset.checked_add(*size as usize).ok_or(())?;
                if group_end > end {
                    return Err(());
                }
                let header = GroupHeader {
                    size: *size,
                    label: *label,
                    group_type: *group_type,
                    stamp: *stamp,
                    unknown1: *unknown1,
                    version: *version,
                    unknown2: *unknown2,
                };
                if !group_header_matches(data, offset, &header) {
                    return Err(());
                }
                let group_children = decode_nodes(
                    children,
                    data,
                    offset + GROUP_HEADER_SIZE,
                    group_end,
                    depth + 1,
                )?;
                decoded.push(Node::Group(Group {
                    header,
                    children: group_children,
                    offset: offset as u64,
                }));
                position = group_end;
            }
        }
    }
    if position != end {
        return Err(());
    }
    Ok(decoded)
}

fn record_header_matches(data: &Bytes, offset: usize, header: &RecordHeader) -> bool {
    if header.sig == *b"GRUP" {
        return false;
    }
    let mut bytes = [0; RECORD_HEADER_SIZE];
    bytes[..4].copy_from_slice(&header.sig);
    bytes[4..8].copy_from_slice(&header.data_size.to_le_bytes());
    bytes[8..12].copy_from_slice(&header.flags.to_le_bytes());
    bytes[12..16].copy_from_slice(&header.form_id.to_le_bytes());
    bytes[16..20].copy_from_slice(&header.vc_info.to_le_bytes());
    bytes[20..22].copy_from_slice(&header.form_version.to_le_bytes());
    bytes[22..24].copy_from_slice(&header.vc_info2.to_le_bytes());
    data.get(offset..offset + RECORD_HEADER_SIZE)
        .is_some_and(|source| source == bytes.as_slice())
}

fn group_header_matches(data: &Bytes, offset: usize, header: &GroupHeader) -> bool {
    let mut bytes = [0; GROUP_HEADER_SIZE];
    bytes[..4].copy_from_slice(b"GRUP");
    bytes[4..8].copy_from_slice(&header.size.to_le_bytes());
    bytes[8..12].copy_from_slice(&header.label);
    bytes[12..16].copy_from_slice(&header.group_type.to_le_bytes());
    bytes[16..18].copy_from_slice(&header.stamp.to_le_bytes());
    bytes[18..20].copy_from_slice(&header.unknown1.to_le_bytes());
    bytes[20..22].copy_from_slice(&header.version.to_le_bytes());
    bytes[22..24].copy_from_slice(&header.unknown2.to_le_bytes());
    data.get(offset..offset + GROUP_HEADER_SIZE)
        .is_some_and(|source| source == bytes.as_slice())
}

fn entry_path(
    dir: &Path,
    source: &Path,
    file_size: u64,
    modified_ns: Option<u128>,
    version: u32,
) -> std::path::PathBuf {
    dir.join(format!(
        "{:016x}.bin",
        cache_key(source, file_size, modified_ns, version)
    ))
}

fn cache_key(source: &Path, file_size: u64, modified_ns: Option<u128>, version: u32) -> u64 {
    let path = source.as_os_str().as_encoded_bytes();
    let mut hash = FNV_OFFSET;
    hash_bytes(&mut hash, &version.to_le_bytes());
    hash_bytes(&mut hash, &(path.len() as u64).to_le_bytes());
    hash_bytes(&mut hash, path);
    hash_bytes(&mut hash, &file_size.to_le_bytes());
    match modified_ns {
        Some(ns) => {
            hash_bytes(&mut hash, &[1]);
            hash_bytes(&mut hash, &ns.to_le_bytes());
        }
        None => hash_bytes(&mut hash, &[0]),
    }
    hash
}

fn hash_bytes(hash: &mut u64, bytes: &[u8]) {
    for byte in bytes {
        *hash = (*hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME);
    }
}

fn prune(dir: &Path) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let mut files: Vec<_> = entries
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            if path.extension().is_none_or(|ext| ext != "bin") {
                return None;
            }
            let metadata = entry.metadata().ok()?;
            metadata.is_file().then_some((
                path,
                metadata.len(),
                metadata.modified().unwrap_or(UNIX_EPOCH),
            ))
        })
        .collect();
    let total = files
        .iter()
        .fold(0u64, |total, (_, size, _)| total.saturating_add(*size));
    if total <= MAX_TOTAL_BYTES {
        return Ok(());
    }
    files.sort_by_key(|(_, _, modified)| *modified);
    let mut total = total;
    for (path, size, _) in files {
        if total <= MAX_TOTAL_BYTES {
            break;
        }
        std::fs::remove_file(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        total = total.saturating_sub(size);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin::Plugin;
    use bytes::Bytes;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_ID: AtomicU64 = AtomicU64::new(0);

    fn test_dir() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "fnv-esm-cache-{}-{}",
            std::process::id(),
            TEST_ID.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn plugin_bytes(extra_bytes: usize) -> Vec<u8> {
        let mut header_data = b"HEDR".to_vec();
        header_data.extend_from_slice(&12u16.to_le_bytes());
        header_data.extend_from_slice(&1.0f32.to_le_bytes());
        header_data.extend_from_slice(&0i32.to_le_bytes());
        header_data.extend_from_slice(&0u32.to_le_bytes());
        let tes4 = Node::Record(Record {
            header: RecordHeader {
                sig: *b"TES4",
                data_size: header_data.len() as u32,
                flags: 0,
                form_id: 0,
                vc_info: 0,
                form_version: 15,
                vc_info2: 0,
            },
            raw: Bytes::from(header_data),
            offset: 0,
        });
        let mut nodes = vec![tes4];
        if extra_bytes > 0 {
            nodes.push(Node::Group(Group {
                header: GroupHeader {
                    size: 0,
                    label: *b"TEST",
                    group_type: 0,
                    stamp: 0,
                    unknown1: 0,
                    version: 0,
                    unknown2: 0,
                },
                children: vec![Node::Record(Record {
                    header: RecordHeader {
                        sig: *b"DATA",
                        data_size: extra_bytes as u32,
                        flags: 0,
                        form_id: 1,
                        vc_info: 0,
                        form_version: 15,
                        vc_info2: 0,
                    },
                    raw: Bytes::from(vec![0; extra_bytes]),
                    offset: 0,
                })],
                offset: 0,
            }));
        }
        let mut bytes = Vec::new();
        crate::raw::write_nodes(&nodes, &mut bytes);
        bytes
    }

    fn source_identity(path: &Path) -> (std::path::PathBuf, u64, Option<u128>) {
        let source = std::fs::canonicalize(path).unwrap();
        let metadata = std::fs::metadata(path).unwrap();
        let modified = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_nanos());
        (source, metadata.len(), modified)
    }

    #[test]
    fn cache_identity_changes_with_version_size_and_mtime() {
        let path = Path::new("/data/FalloutNV.esm");
        let key = cache_key(path, 100, Some(10), ESM_CACHE_VERSION);
        assert_ne!(key, cache_key(path, 100, Some(10), ESM_CACHE_VERSION + 1));
        assert_ne!(key, cache_key(path, 101, Some(10), ESM_CACHE_VERSION));
        assert_ne!(key, cache_key(path, 100, Some(11), ESM_CACHE_VERSION));
    }

    #[test]
    fn small_plugins_bypass_the_disk_cache() {
        let root = test_dir();
        let path = root.join("tiny.esp");
        std::fs::write(&path, plugin_bytes(0)).unwrap();
        assert!(std::fs::metadata(&path).unwrap().len() < MIN_PLUGIN_BYTES);
        Plugin::open_cached(&path, &root.join("esm-index")).unwrap();
        assert!(!root.join("esm-index").exists());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn cached_index_round_trip_matches_fresh_parse() {
        let root = test_dir();
        let path = root.join("large.esm");
        let source_bytes = plugin_bytes(MIN_PLUGIN_BYTES as usize);
        std::fs::write(&path, &source_bytes).unwrap();
        let dir = root.join("esm-index");

        let parsed = Plugin::open(&path).unwrap();
        let expected = parsed.to_bytes();
        let cached = Plugin::open_cached(&path, &dir).unwrap();
        assert_eq!(cached.to_bytes(), expected);
        let warm = Plugin::open_cached(&path, &dir).unwrap();
        assert_eq!(warm.to_bytes(), expected);

        let (source, size, modified) = source_identity(&path);
        let data = crate::plugin::map_file(&path).unwrap();
        assert!(load(&dir, &source, size, modified, &data).is_some());
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn corrupt_cache_falls_back_to_parse_and_replaces_entry() {
        let root = test_dir();
        let path = root.join("large.esm");
        let source_bytes = plugin_bytes(MIN_PLUGIN_BYTES as usize);
        std::fs::write(&path, &source_bytes).unwrap();
        let dir = root.join("esm-index");
        std::fs::create_dir_all(&dir).unwrap();
        let (source, size, modified) = source_identity(&path);
        let entry = entry_path(&dir, &source, size, modified, ESM_CACHE_VERSION);
        std::fs::write(&entry, [0x80]).unwrap();

        let parsed = Plugin::open_cached(&path, &dir).unwrap();
        assert_eq!(parsed.to_bytes(), source_bytes);
        let data = crate::plugin::map_file(&path).unwrap();
        assert!(load(&dir, &source, size, modified, &data).is_some());
        let _ = std::fs::remove_dir_all(root);
    }
}
