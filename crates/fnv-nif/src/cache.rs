//! Persistent disk cache for parsed and schema-decoded NIF files (Phase 7).
//!
//! Stores `(NifFile, Decoded)` keyed by VFS source metadata (loose file or BSA archive
//! path/size/mtime + normalized entry path). Small NIFs under [`MIN_NIF_BYTES`] bypass
//! disk I/O; corrupt, mismatched, or oversized entries fall back cleanly to normal
//! parsing without failing loads.

use crate::file::{BlockStatus, NifFile, RawBlock};
use crate::header::{BsHeader, Footer, Header, RawString};
use crate::scene::Decoded;
use crate::value::{Struct, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::UNIX_EPOCH;

pub const NIF_CACHE_VERSION: u32 = 1;
pub const MIN_NIF_BYTES: u64 = 16 * 1024;
const MAX_ENTRY_BYTES: u64 = 16 * 1024 * 1024;
const MAX_TOTAL_BYTES: u64 = 512 * 1024 * 1024;
const MAGIC: &[u8; 8] = b"NVFNIF01";
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
static TEMP_ID: AtomicU64 = AtomicU64::new(0);
static CACHE_SIZE_ESTIMATE: AtomicU64 = AtomicU64::new(0);
static CACHE_STORE_COUNT: AtomicU64 = AtomicU64::new(0);

/// VFS source metadata identifying the exact NIF bytes without hashing the file contents.
#[derive(Debug, Clone, Copy)]
pub struct SourceKey<'a> {
    pub source_path: &'a [u8],
    pub source_size: u64,
    pub modified_ns: Option<u128>,
    pub entry_path: &'a str,
}

pub fn load(dir: &Path, key: &SourceKey<'_>) -> Option<(NifFile, Decoded)> {
    let path = entry_path(dir, key);
    let meta = std::fs::metadata(&path).ok()?;
    if meta.len() > MAX_ENTRY_BYTES || meta.len() < 20 {
        return None;
    }
    let bytes = std::fs::read(&path).ok()?;
    if bytes.len() < 20 || &bytes[..8] != MAGIC {
        return None;
    }
    let version = u32::from_le_bytes(bytes[8..12].try_into().ok()?);
    if version != NIF_CACHE_VERSION {
        return None;
    }
    let stored_hash = u64::from_le_bytes(bytes[12..20].try_into().ok()?);
    let payload = &bytes[20..];
    if fnv1a(payload) != stored_hash {
        return None;
    }
    let mut r = Reader::new(payload);
    let src_path = r.bytes()?;
    let src_size = r.u64()?;
    let mod_ns = r.opt_u128()?;
    let ep = r.str()?;
    if src_path != key.source_path || src_size != key.source_size || mod_ns != key.modified_ns || ep != key.entry_path {
        return None;
    }
    let file = decode_nif_file(&mut r)?;
    let decoded = decode_decoded(&mut r)?;
    if r.pos != r.buf.len() {
        return None;
    }
    Some((file, decoded))
}

pub fn store(dir: &Path, key: &SourceKey<'_>, raw_len: u64, file: &NifFile, decoded: &Decoded) {
    if raw_len < MIN_NIF_BYTES {
        return;
    }
    // Skip caching files with codec errors so error diagnostics are always fresh.
    if decoded.blocks.iter().any(|b| matches!(b, Err(BlockStatus::Error(_)))) {
        return;
    }
    let mut payload = Vec::with_capacity(raw_len as usize);
    let mut w = Writer(&mut payload);
    w.bytes(key.source_path);
    w.u64(key.source_size);
    w.opt_u128(key.modified_ns);
    w.str(key.entry_path);
    encode_nif_file(&mut w, file);
    encode_decoded(&mut w, decoded);

    let total_len = 20u64.saturating_add(payload.len() as u64);
    if total_len > MAX_ENTRY_BYTES {
        return;
    }
    let mut out = Vec::with_capacity(total_len as usize);
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&NIF_CACHE_VERSION.to_le_bytes());
    out.extend_from_slice(&fnv1a(&payload).to_le_bytes());
    out.extend_from_slice(&payload);

    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    let path = entry_path(dir, key);
    let seq = TEMP_ID.fetch_add(1, Ordering::Relaxed);
    let tmp = dir.join(format!(".tmp-{}-{seq}", std::process::id()));
    if std::fs::write(&tmp, &out).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return;
    }
    if std::fs::rename(&tmp, &path).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return;
    }
    let previous = CACHE_SIZE_ESTIMATE.fetch_add(total_len, Ordering::Relaxed);
    let estimate = previous.saturating_add(total_len);
    let reconciliation_due = CACHE_STORE_COUNT.fetch_add(1, Ordering::Relaxed) % 64 == 63;
    if previous == 0 || estimate >= MAX_TOTAL_BYTES || reconciliation_due {
        let total = enforce_budget(dir);
        CACHE_SIZE_ESTIMATE.store(total, Ordering::Relaxed);
    }
}

fn entry_path(dir: &Path, key: &SourceKey<'_>) -> PathBuf {
    let mut h = FNV_OFFSET;
    h = fnv_update(h, &NIF_CACHE_VERSION.to_le_bytes());
    h = fnv_update(h, key.source_path);
    h = fnv_update(h, &[0]);
    h = fnv_update(h, &key.source_size.to_le_bytes());
    if let Some(ns) = key.modified_ns {
        h = fnv_update(h, &[1]);
        h = fnv_update(h, &ns.to_le_bytes());
    } else {
        h = fnv_update(h, &[0]);
    }
    h = fnv_update(h, key.entry_path.as_bytes());
    dir.join(format!("{h:016x}.nifcache"))
}

fn fnv1a(bytes: &[u8]) -> u64 {
    fnv_update(FNV_OFFSET, bytes)
}

fn fnv_update(mut h: u64, bytes: &[u8]) -> u64 {
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(FNV_PRIME);
    }
    h
}

fn enforce_budget(dir: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
    let mut files: Vec<(PathBuf, u64, u128)> = Vec::new();
    let mut total = 0u64;
    for entry in rd.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("nifcache") {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        let len = meta.len();
        let mtime = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
        total = total.saturating_add(len);
        files.push((path, len, mtime));
    }
    if total <= MAX_TOTAL_BYTES {
        return total;
    }
    files.sort_by_key(|(_, _, mtime)| *mtime);
    for (path, len, _) in files {
        if total <= MAX_TOTAL_BYTES {
            break;
        }
        if std::fs::remove_file(path).is_ok() {
            total = total.saturating_sub(len);
        }
    }
    total
}

struct Writer<'a>(&'a mut Vec<u8>);

impl Writer<'_> {
    fn u8(&mut self, v: u8) { self.0.push(v); }
    fn bool(&mut self, v: bool) { self.u8(u8::from(v)); }
    fn u16(&mut self, v: u16) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn u32(&mut self, v: u32) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn i32(&mut self, v: i32) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn u64(&mut self, v: u64) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn i64(&mut self, v: i64) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn f32(&mut self, v: f32) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn usize(&mut self, v: usize) { self.u64(v as u64); }
    fn bytes(&mut self, v: &[u8]) {
        self.usize(v.len());
        self.0.extend_from_slice(v);
    }
    fn str(&mut self, v: &str) { self.bytes(v.as_bytes()); }
    fn opt_u32(&mut self, v: Option<u32>) {
        match v {
            Some(x) => { self.u8(1); self.u32(x); }
            None => self.u8(0),
        }
    }
    fn opt_u128(&mut self, v: Option<u128>) {
        match v {
            Some(x) => { self.u8(1); self.0.extend_from_slice(&x.to_le_bytes()); }
            None => self.u8(0),
        }
    }
    fn opt_bytes(&mut self, v: Option<&[u8]>) {
        match v {
            Some(b) => { self.u8(1); self.bytes(b); }
            None => self.u8(0),
        }
    }
}

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(buf: &'a [u8]) -> Self { Self { buf, pos: 0 } }
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(n)?;
        let slice = self.buf.get(self.pos..end)?;
        self.pos = end;
        Some(slice)
    }
    fn u8(&mut self) -> Option<u8> { Some(self.take(1)?[0]) }
    fn bool(&mut self) -> Option<bool> {
        match self.u8()? {
            0 => Some(false),
            1 => Some(true),
            _ => None,
        }
    }
    fn u16(&mut self) -> Option<u16> { Some(u16::from_le_bytes(self.take(2)?.try_into().ok()?)) }
    fn u32(&mut self) -> Option<u32> { Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?)) }
    fn i32(&mut self) -> Option<i32> { Some(i32::from_le_bytes(self.take(4)?.try_into().ok()?)) }
    fn u64(&mut self) -> Option<u64> { Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?)) }
    fn i64(&mut self) -> Option<i64> { Some(i64::from_le_bytes(self.take(8)?.try_into().ok()?)) }
    fn f32(&mut self) -> Option<f32> { Some(f32::from_le_bytes(self.take(4)?.try_into().ok()?)) }
    fn usize(&mut self) -> Option<usize> { usize::try_from(self.u64()?).ok() }
    fn bytes(&mut self) -> Option<&'a [u8]> {
        let n = self.usize()?;
        self.take(n)
    }
    fn str(&mut self) -> Option<&'a str> { std::str::from_utf8(self.bytes()?).ok() }
    fn opt_u32(&mut self) -> Option<Option<u32>> {
        match self.u8()? {
            0 => Some(None),
            1 => Some(Some(self.u32()?)),
            _ => None,
        }
    }
    fn opt_u128(&mut self) -> Option<Option<u128>> {
        match self.u8()? {
            0 => Some(None),
            1 => Some(Some(u128::from_le_bytes(self.take(16)?.try_into().ok()?))),
            _ => None,
        }
    }
    fn opt_bytes(&mut self) -> Option<Option<Vec<u8>>> {
        match self.u8()? {
            0 => Some(None),
            1 => Some(Some(self.bytes()?.to_vec())),
            _ => None,
        }
    }
}

fn encode_nif_file(w: &mut Writer<'_>, f: &NifFile) {
    let h = &f.header;
    w.bytes(&h.header_string);
    w.u32(h.version);
    w.u8(h.endian);
    w.u32(h.user_version);
    w.u32(h.num_blocks);
    match &h.bs {
        Some(bs) => {
            w.u8(1);
            w.u32(bs.bs_version);
            w.bytes(&bs.author);
            w.opt_u32(bs.unknown_int);
            w.opt_bytes(bs.process_script.as_deref());
            w.bytes(&bs.export_script);
            w.opt_bytes(bs.max_filepath.as_deref());
        }
        None => w.u8(0),
    }
    w.usize(h.block_types.len());
    for s in &h.block_types { w.bytes(&s.0); }
    w.usize(h.block_type_index.len());
    for &i in &h.block_type_index { w.u16(i); }
    match &h.block_sizes {
        Some(v) => { w.u8(1); w.usize(v.len()); for &x in v { w.u32(x); } }
        None => w.u8(0),
    }
    w.opt_u32(h.max_string_length);
    match &h.strings {
        Some(v) => { w.u8(1); w.usize(v.len()); for s in v { w.bytes(&s.0); } }
        None => w.u8(0),
    }
    w.usize(h.groups.len());
    for &g in &h.groups { w.u32(g); }

    w.usize(f.blocks.len());
    for b in &f.blocks {
        w.str(&b.type_name);
        w.usize(b.range.start);
        w.usize(b.range.end);
    }
    w.usize(f.footer.roots.len());
    for &r in &f.footer.roots { w.i32(r); }
    w.usize(f.trailing);
    w.usize(f.header_len);
    w.bool(f.size_table_ignored);
}

fn decode_nif_file(r: &mut Reader<'_>) -> Option<NifFile> {
    let header_string = r.bytes()?.to_vec();
    let version = r.u32()?;
    let endian = r.u8()?;
    let user_version = r.u32()?;
    let num_blocks = r.u32()?;
    let bs = match r.u8()? {
        0 => None,
        1 => Some(BsHeader {
            bs_version: r.u32()?,
            author: r.bytes()?.to_vec(),
            unknown_int: r.opt_u32()?,
            process_script: r.opt_bytes()?,
            export_script: r.bytes()?.to_vec(),
            max_filepath: r.opt_bytes()?,
        }),
        _ => return None,
    };
    let n_bt = r.usize()?;
    let mut block_types = Vec::with_capacity(n_bt);
    for _ in 0..n_bt { block_types.push(RawString(r.bytes()?.to_vec())); }
    let n_bti = r.usize()?;
    let mut block_type_index = Vec::with_capacity(n_bti);
    for _ in 0..n_bti { block_type_index.push(r.u16()?); }
    let block_sizes = match r.u8()? {
        0 => None,
        1 => {
            let n = r.usize()?;
            let mut v = Vec::with_capacity(n);
            for _ in 0..n { v.push(r.u32()?); }
            Some(v)
        }
        _ => return None,
    };
    let max_string_length = r.opt_u32()?;
    let strings = match r.u8()? {
        0 => None,
        1 => {
            let n = r.usize()?;
            let mut v = Vec::with_capacity(n);
            for _ in 0..n { v.push(RawString(r.bytes()?.to_vec())); }
            Some(v)
        }
        _ => return None,
    };
    let n_g = r.usize()?;
    let mut groups = Vec::with_capacity(n_g);
    for _ in 0..n_g { groups.push(r.u32()?); }

    let n_blocks = r.usize()?;
    let mut blocks = Vec::with_capacity(n_blocks);
    for _ in 0..n_blocks {
        let type_name = r.str()?.to_string();
        let start = r.usize()?;
        let end = r.usize()?;
        blocks.push(RawBlock { type_name, range: start..end });
    }
    let n_roots = r.usize()?;
    let mut roots = Vec::with_capacity(n_roots);
    for _ in 0..n_roots { roots.push(r.i32()?); }
    let trailing = r.usize()?;
    let header_len = r.usize()?;
    let size_table_ignored = r.bool()?;

    Some(NifFile {
        header: Header {
            header_string,
            version,
            endian,
            user_version,
            num_blocks,
            bs,
            block_types,
            block_type_index,
            block_sizes,
            max_string_length,
            strings,
            groups,
        },
        blocks,
        footer: Footer { roots },
        trailing,
        header_len,
        size_table_ignored,
    })
}

fn encode_decoded(w: &mut Writer<'_>, d: &Decoded) {
    w.usize(d.blocks.len());
    for b in &d.blocks {
        match b {
            Ok(s) => { w.u8(0); encode_struct(w, s); }
            Err(BlockStatus::Ok) => w.u8(1),
            Err(BlockStatus::Unknown) => w.u8(2),
            Err(BlockStatus::Short { consumed, size }) => {
                w.u8(3);
                w.usize(*consumed);
                w.usize(*size);
            }
            Err(BlockStatus::Error(_)) => w.u8(2),
        }
    }
    w.usize(d.lineage.len());
    for lin in &d.lineage {
        w.usize(lin.len());
        for t in lin { w.str(t); }
    }
}

fn decode_decoded(r: &mut Reader<'_>) -> Option<Decoded> {
    let n_b = r.usize()?;
    let mut blocks = Vec::with_capacity(n_b);
    for _ in 0..n_b {
        match r.u8()? {
            0 => blocks.push(Ok(decode_struct(r)?)),
            1 => blocks.push(Err(BlockStatus::Ok)),
            2 => blocks.push(Err(BlockStatus::Unknown)),
            3 => blocks.push(Err(BlockStatus::Short { consumed: r.usize()?, size: r.usize()? })),
            _ => return None,
        }
    }
    let n_l = r.usize()?;
    let mut lineage = Vec::with_capacity(n_l);
    for _ in 0..n_l {
        let m = r.usize()?;
        let mut lin = Vec::with_capacity(m);
        for _ in 0..m { lin.push(r.str()?.to_string()); }
        lineage.push(lin);
    }
    Some(Decoded { blocks, lineage })
}

fn encode_struct(w: &mut Writer<'_>, s: &Struct) {
    w.usize(s.fields.len());
    for (name, val) in &s.fields {
        w.str(name);
        encode_value(w, val);
    }
}

fn decode_struct(r: &mut Reader<'_>) -> Option<Struct> {
    let n = r.usize()?;
    let mut fields = Vec::with_capacity(n);
    for _ in 0..n {
        let name: Arc<str> = Arc::from(r.str()?);
        let val = decode_value(r)?;
        fields.push((name, val));
    }
    Some(Struct { fields })
}

fn encode_value(w: &mut Writer<'_>, v: &Value) {
    match v {
        Value::Bool(b) => { w.u8(0); w.bool(*b); }
        Value::Int(i) => { w.u8(1); w.i64(*i); }
        Value::Float(f) => { w.u8(2); w.f32(*f); }
        Value::Str { index, text } => {
            w.u8(3);
            w.opt_u32(*index);
            match text {
                Some(t) => { w.u8(1); w.str(t); }
                None => w.u8(0),
            }
        }
        Value::Ref(x) => { w.u8(4); w.i32(*x); }
        Value::Ptr(x) => { w.u8(5); w.i32(*x); }
        Value::Floats(v) => { w.u8(6); w.usize(v.len()); for &f in v { w.f32(f); } }
        Value::Bytes(b) => { w.u8(7); w.bytes(b); }
        Value::FloatList { dim, data } => {
            w.u8(8);
            w.u8(*dim);
            w.usize(data.len());
            for &f in data { w.f32(f); }
        }
        Value::IntList(v) => { w.u8(9); w.usize(v.len()); for &i in v { w.i64(i); } }
        Value::RefList(v) => { w.u8(10); w.usize(v.len()); for &x in v { w.i32(x); } }
        Value::List(v) => { w.u8(11); w.usize(v.len()); for item in v { encode_value(w, item); } }
        Value::Struct(s) => { w.u8(12); encode_struct(w, s); }
    }
}

fn decode_value(r: &mut Reader<'_>) -> Option<Value> {
    match r.u8()? {
        0 => Some(Value::Bool(r.bool()?)),
        1 => Some(Value::Int(r.i64()?)),
        2 => Some(Value::Float(r.f32()?)),
        3 => {
            let index = r.opt_u32()?;
            let text = match r.u8()? {
                0 => None,
                1 => Some(r.str()?.to_string()),
                _ => return None,
            };
            Some(Value::Str { index, text })
        }
        4 => Some(Value::Ref(r.i32()?)),
        5 => Some(Value::Ptr(r.i32()?)),
        6 => {
            let n = r.usize()?;
            let mut v = Vec::with_capacity(n);
            for _ in 0..n { v.push(r.f32()?); }
            Some(Value::Floats(v))
        }
        7 => Some(Value::Bytes(r.bytes()?.to_vec())),
        8 => {
            let dim = r.u8()?;
            let n = r.usize()?;
            let mut data = Vec::with_capacity(n);
            for _ in 0..n { data.push(r.f32()?); }
            Some(Value::FloatList { dim, data })
        }
        9 => {
            let n = r.usize()?;
            let mut v = Vec::with_capacity(n);
            for _ in 0..n { v.push(r.i64()?); }
            Some(Value::IntList(v))
        }
        10 => {
            let n = r.usize()?;
            let mut v = Vec::with_capacity(n);
            for _ in 0..n { v.push(r.i32()?); }
            Some(Value::RefList(v))
        }
        11 => {
            let n = r.usize()?;
            let mut v = Vec::with_capacity(n);
            for _ in 0..n { v.push(decode_value(r)?); }
            Some(Value::List(v))
        }
        12 => Some(Value::Struct(decode_struct(r)?)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (NifFile, Decoded) {
        let file = NifFile {
            header: Header {
                header_string: b"Gamebryo File Format, Version 20.2.0.7".to_vec(),
                version: 0x1402_0007,
                endian: 1,
                user_version: 11,
                num_blocks: 1,
                bs: None,
                block_types: vec![RawString(b"NiNode".to_vec())],
                block_type_index: vec![0],
                block_sizes: Some(vec![16]),
                max_string_length: Some(10),
                strings: Some(vec![RawString(b"Scene Root".to_vec())]),
                groups: vec![],
            },
            blocks: vec![RawBlock { type_name: "NiNode".into(), range: 64..80 }],
            footer: Footer { roots: vec![0] },
            trailing: 0,
            header_len: 64,
            size_table_ignored: false,
        };
        let mut s = Struct::default();
        s.fields.push((Arc::from("name"), Value::Str { index: Some(0), text: Some("Scene Root".into()) }));
        s.fields.push((Arc::from("verts"), Value::FloatList { dim: 3, data: vec![1.0, 2.0, 3.0] }));
        let decoded = Decoded {
            blocks: vec![Ok(s)],
            lineage: vec![vec!["NiNode".into(), "NiAVObject".into()]],
        };
        (file, decoded)
    }

    #[test]
    fn round_trip_corruption_and_small_bypass() {
        let dir = std::env::temp_dir().join(format!("fnv-nif-cache-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let key = SourceKey {
            source_path: b"/data/meshes.bsa",
            source_size: 1_000_000,
            modified_ns: Some(42),
            entry_path: r"meshes\test\rock.nif",
        };
        let (file, decoded) = sample();

        // Small assets bypass disk storage.
        store(&dir, &key, MIN_NIF_BYTES - 1, &file, &decoded);
        assert!(load(&dir, &key).is_none());

        // Large enough assets round-trip cleanly.
        store(&dir, &key, MIN_NIF_BYTES, &file, &decoded);
        let (f2, d2) = load(&dir, &key).expect("cache hit");
        assert_eq!(f2.header, file.header);
        assert_eq!(f2.blocks.len(), 1);
        assert_eq!(d2.blocks, decoded.blocks);
        assert_eq!(d2.lineage, decoded.lineage);

        // Changed source metadata misses.
        let moved = SourceKey { source_size: 1_000_001, ..key };
        assert!(load(&dir, &moved).is_none());

        // Corrupted payload falls back cleanly.
        let p = entry_path(&dir, &key);
        let mut bytes = std::fs::read(&p).unwrap();
        let last = bytes.len() - 1;
        bytes[last] ^= 0xff;
        std::fs::write(&p, bytes).unwrap();
        assert!(load(&dir, &key).is_none());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
