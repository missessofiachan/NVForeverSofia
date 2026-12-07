//! Engine-neutral collision shapes (`fnv_collide::shape`) to rapier shapes.
//!
//! The shape API is a tree (compound children may be compounds or triangle meshes);
//! rapier forbids nested composite shapes, so the tree is flattened into leaves, each with
//! its pose relative to the body. Every leaf becomes one collider on the body.
//! Conventions: docs/spec-notes/physics.md §2.

use crate::cache::CookedShapeCache;
use fnv_collide::{Iso, Shape};
use rapier3d::math::{Matrix, Pose, Rotation, Vector};
use rapier3d::prelude::SharedShape;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

const COOKED_CACHE_KEY_VERSION: u16 = 1;
const COOKED_CACHE_MIN_TRIANGLES: usize = 256;

/// Why a shape (or part of one) was not converted. Nothing is dropped silently: callers
/// count these.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ConvertError {
    #[error("rotation is not orthonormal (max error {0})")]
    NotRotation(f32),
    #[error("non-finite or non-positive dimension")]
    BadDimension,
    #[error("convex hull of {0} points is degenerate")]
    DegenerateHull(usize),
    #[error("triangle mesh rejected: {0}")]
    BadTriMesh(String),
    #[error("triangle index out of range")]
    BadIndex,
    #[error("a query shape must be a single convex shape, not a compound")]
    NotSingleShape,
}

/// A converted leaf: its pose relative to the body, the rapier shape, and the
/// per-triangle material codes of a triangle mesh (empty otherwise). Cloning shares the
/// shape and the codes.
#[derive(Clone)]
pub struct Leaf {
    pub pose: Pose,
    pub shape: SharedShape,
    pub materials: Arc<[u32]>,
}

/// Largest deviation of `r·rᵀ` from identity tolerated for a stored rotation. NIF and
/// reference rotations are stored as floats; small drift is expected [hypothesis].
pub const ROTATION_TOLERANCE: f32 = 1e-3;

/// Row-major 3×3 rotation (rotating column vectors) to a unit quaternion.
pub fn rotation(r: &[f32; 9]) -> Result<Rotation, ConvertError> {
    // glam matrices are column-major: reading the row-major array as columns transposes it.
    let m = Matrix::from_cols_array(r).transpose();
    let e = (m * m.transpose() - Matrix::IDENTITY).to_cols_array().iter().fold(0.0f32, |a, v| a.max(v.abs()));
    if !e.is_finite() || e > ROTATION_TOLERANCE || m.determinant() <= 0.0 {
        return Err(ConvertError::NotRotation(e));
    }
    Ok(Rotation::from_mat3(&m).normalize())
}

pub fn vec3(p: [f32; 3]) -> Vector {
    Vector::new(p[0], p[1], p[2])
}

pub fn arr3(v: Vector) -> [f32; 3] {
    [v.x, v.y, v.z]
}

/// `iso` as a pose, with its translation multiplied by the uniform `scale` that is baked
/// into the shapes it places.
/// A non-finite translation (a broken mod's file) is refused here, before it can reach
/// rapier, where one NaN position poisons the whole physics world.
pub fn pose(iso: &Iso, scale: f32) -> Result<Pose, ConvertError> {
    let t = vec3(iso.translation) * scale;
    if !t.is_finite() {
        return Err(ConvertError::BadDimension);
    }
    Ok(Pose::from_parts(t, rotation(&iso.rotation)?))
}

fn finite_pos(v: f32) -> Result<f32, ConvertError> {
    if v.is_finite() && v > 0.0 {
        Ok(v)
    } else {
        Err(ConvertError::BadDimension)
    }
}

/// Flatten `shape`, placed by `iso` (relative to the body) and scaled uniformly by
/// `scale`, into rapier leaves. Leaves that fail are returned as errors next to the ones
/// that converted, so one bad child does not lose the rest of the body.
pub fn leaves(shape: &Shape, iso: &Iso, scale: f32, out: &mut Vec<Leaf>, errors: &mut Vec<ConvertError>) {
    leaves_with_cache(shape, iso, scale, out, errors, None);
}

fn leaves_with_cache(
    shape: &Shape,
    iso: &Iso,
    scale: f32,
    out: &mut Vec<Leaf>,
    errors: &mut Vec<ConvertError>,
    cache: Option<&CookedShapeCache>,
) {
    if let Shape::Compound { children } = shape {
        for (child_iso, child) in children {
            leaves_with_cache(child, &iso.compose(child_iso), scale, out, errors, cache);
        }
        return;
    }
    match pose(iso, scale).and_then(|p| leaf_shape(shape, scale, cache).map(|(s, m)| (p, s, m))) {
        Ok((pose, shape, materials)) => out.push(Leaf { pose, shape, materials }),
        Err(e) => errors.push(e),
    }
}

/// One converted leaf as the cache keeps it: without holding its rapier shape or codes,
/// so they are freed with the last collider (or prepared reference) using them, as when
/// every copy had its own.
struct WeakLeaf {
    pose: Pose,
    shape: Weak<dyn rapier3d::parry::shape::Shape>,
    /// `None`: no codes (a convex leaf).
    materials: Option<Weak<[u32]>>,
}

impl WeakLeaf {
    fn of(l: &Leaf) -> WeakLeaf {
        WeakLeaf { pose: l.pose, shape: Arc::downgrade(&l.shape.0), materials: (!l.materials.is_empty()).then(|| Arc::downgrade(&l.materials)) }
    }

    fn get(&self) -> Option<Leaf> {
        let materials = match &self.materials {
            Some(m) => m.upgrade()?,
            None => Arc::default(),
        };
        Some(Leaf { pose: self.pose, shape: SharedShape(self.shape.upgrade()?), materials })
    }

    fn alive(&self) -> bool {
        self.shape.strong_count() > 0 && self.materials.as_ref().is_none_or(|m| m.strong_count() > 0)
    }
}

/// The leaves and errors of one shape at one scale.
struct Converted {
    shape: Weak<Shape>,
    leaves: Vec<WeakLeaf>,
    errors: Vec<ConvertError>,
}

impl Converted {
    /// Its leaves and errors, when the shape is `shape` and every leaf is still in use.
    fn get(&self, shape: &Arc<Shape>) -> Option<(Vec<Leaf>, Vec<ConvertError>)> {
        self.shape.upgrade().filter(|s| Arc::ptr_eq(s, shape))?;
        let leaves = self.leaves.iter().map(WeakLeaf::get).collect::<Option<Vec<_>>>()?;
        Some((leaves, self.errors.clone()))
    }

    fn alive(&self) -> bool {
        self.shape.strong_count() > 0 && self.leaves.iter().all(WeakLeaf::alive)
    }
}

struct Retained {
    source: Arc<Shape>,
    leaves: Vec<Leaf>,
    errors: Vec<ConvertError>,
    weight: usize,
    stamp: u64,
}

/// Converted shapes by (address of the shared shape, bits of the scale). The `Weak`
/// keeps the address from being reused while the entry exists, so a key whose `Weak`
/// still upgrades is the same shape.
struct LeafCache {
    map: HashMap<(usize, u32), Converted>,
    retained: HashMap<(usize, u32), Retained>,
    retained_weight: usize,
    access_stamp: u64,
    max_retained_entries: usize,
    max_retained_weight: usize,
    /// Entries no longer in use are dropped when the map grows past this.
    prune_at: usize,
}

static LEAF_CACHE: Mutex<Option<LeafCache>> = Mutex::new(None);

/// Entries kept before the first sweep of unused ones [engineering choice].
const LEAF_CACHE_MIN: usize = 1024;
/// Bound the extra geometry retained after its last collider unloads.
const LEAF_CACHE_RETAINED_ENTRIES: usize = 256;
/// Retention weight is vertices + triangle indices + material codes, across all children.
const LEAF_CACHE_RETAINED_WEIGHT: usize = 65_536;

impl LeafCache {
    fn new(max_retained_entries: usize, max_retained_weight: usize) -> LeafCache {
        LeafCache {
            map: HashMap::new(),
            retained: HashMap::new(),
            retained_weight: 0,
            access_stamp: 0,
            max_retained_entries,
            max_retained_weight,
            prune_at: LEAF_CACHE_MIN,
        }
    }

    fn next_stamp(&mut self) -> u64 {
        self.access_stamp = self.access_stamp.wrapping_add(1);
        self.access_stamp
    }

    fn get(
        &mut self,
        key: (usize, u32),
        shape: &Arc<Shape>,
    ) -> Option<(Vec<Leaf>, Vec<ConvertError>)> {
        if self
            .retained
            .get(&key)
            .is_some_and(|entry| Arc::ptr_eq(&entry.source, shape))
        {
            let stamp = self.next_stamp();
            let entry = self.retained.get_mut(&key)?;
            entry.stamp = stamp;
            return Some((entry.leaves.clone(), entry.errors.clone()));
        }
        self.map.get(&key)?.get(shape)
    }

    fn retain(
        &mut self,
        key: (usize, u32),
        shape: Arc<Shape>,
        leaves: Vec<Leaf>,
        errors: Vec<ConvertError>,
        weight: usize,
    ) {
        if weight == 0 || weight > self.max_retained_weight || self.max_retained_entries == 0 {
            return;
        }
        if let Some(old) = self.retained.remove(&key) {
            self.retained_weight -= old.weight;
        }
        let stamp = self.next_stamp();
        self.retained_weight += weight;
        self.retained.insert(
            key,
            Retained {
                source: shape,
                leaves,
                errors,
                weight,
                stamp,
            },
        );
        while self.retained.len() > self.max_retained_entries
            || self.retained_weight > self.max_retained_weight
        {
            let oldest = self
                .retained
                .iter()
                .min_by_key(|(_, entry)| entry.stamp)
                .map(|(&key, _)| key);
            let Some(oldest) = oldest else { break };
            if let Some(old) = self.retained.remove(&oldest) {
                self.retained_weight -= old.weight;
            }
        }
    }
}

fn retention_weight(shape: &Shape) -> usize {
    match shape {
        Shape::Box { .. } | Shape::Sphere { .. } => 1,
        Shape::Capsule { .. } => 2,
        Shape::ConvexHull { points } => points.len(),
        Shape::TriMesh {
            vertices,
            triangles,
            materials,
        } => vertices
            .len()
            .saturating_add(triangles.len().saturating_mul(3))
            .saturating_add(materials.len()),
        Shape::Compound { children } => children.iter().fold(0usize, |weight, (_, child)| {
            weight.saturating_add(retention_weight(child))
        }),
    }
}

/// [`leaves`] of a shared shape at the body's origin, converted once per shape and scale
/// while any copy is in use: the placed copies of a model at one scale get clones of the
/// same rapier shapes (a triangle mesh's BVH, a convex hull) and material codes, where
/// each used to build its own (issue #1085). The result is the same as [`leaves`]'s.
/// Recently used small conversions remain strongly held within the cache's entry and
/// geometry-weight bounds, so streaming the same model back in can reuse its cooked shapes.
pub fn shared_leaves(
    shape: &Arc<Shape>,
    scale: f32,
    out: &mut Vec<Leaf>,
    errors: &mut Vec<ConvertError>,
) {
    shared_leaves_with_cache(shape, scale, out, errors, None);
}

pub fn shared_leaves_with_cache(
    shape: &Arc<Shape>,
    scale: f32,
    out: &mut Vec<Leaf>,
    errors: &mut Vec<ConvertError>,
    cooked_cache: Option<&CookedShapeCache>,
) {
    let key = (Arc::as_ptr(shape) as usize, scale.to_bits());
    let found = LEAF_CACHE
        .lock()
        .ok()
        .and_then(|mut cache| cache.as_mut()?.get(key, shape));
    let (made, failed) = found.unwrap_or_else(|| {
        let (mut l, mut e) = (Vec::new(), Vec::new());
        leaves_with_cache(shape, &Iso::IDENTITY, scale, &mut l, &mut e, cooked_cache);
        if let Ok(mut cache) = LEAF_CACHE.lock() {
            let cache = cache.get_or_insert_with(|| {
                LeafCache::new(LEAF_CACHE_RETAINED_ENTRIES, LEAF_CACHE_RETAINED_WEIGHT)
            });
            cache.map.insert(
                key,
                Converted {
                    shape: Arc::downgrade(shape),
                    leaves: l.iter().map(WeakLeaf::of).collect(),
                    errors: e.clone(),
                },
            );
            cache.retain(
                key,
                Arc::clone(shape),
                l.clone(),
                e.clone(),
                retention_weight(shape),
            );
            if cache.map.len() > cache.prune_at {
                cache.map.retain(|_, c| c.alive());
                cache.prune_at = (2 * cache.map.len()).max(LEAF_CACHE_MIN);
            }
        }
        (l, e)
    });
    out.extend(made);
    errors.extend(failed);
}

fn leaf_shape(
    shape: &Shape,
    s: f32,
    cache: Option<&CookedShapeCache>,
) -> Result<(SharedShape, Arc<[u32]>), ConvertError> {
    let s = finite_pos(s)?;
    let p = |p: &[f32; 3]| -> Result<Vector, ConvertError> {
        let v = vec3(*p) * s;
        if v.is_finite() {
            Ok(v)
        } else {
            Err(ConvertError::BadDimension)
        }
    };
    Ok(match shape {
        Shape::Box { half_extents: h } => (
            SharedShape::cuboid(finite_pos(h[0] * s)?, finite_pos(h[1] * s)?, finite_pos(h[2] * s)?),
            Arc::default(),
        ),
        Shape::Sphere { radius } => (SharedShape::ball(finite_pos(radius * s)?), Arc::default()),
        Shape::Capsule { a, b, radius } => (SharedShape::capsule(p(a)?, p(b)?, finite_pos(radius * s)?), Arc::default()),
        Shape::ConvexHull { points } => {
            let pts = points.iter().map(p).collect::<Result<Vec<_>, _>>()?;
            // Large faces keep their whole face in contact (`crate::hull`).
            (crate::hull::convex_hull(&pts).ok_or(ConvertError::DegenerateHull(pts.len()))?, Arc::default())
        }
        Shape::TriMesh {
            vertices,
            triangles,
            materials,
        } => {
            if triangles
                .iter()
                .flatten()
                .any(|&i| i as usize >= vertices.len())
            {
                return Err(ConvertError::BadIndex);
            }
            for vertex in vertices {
                p(vertex)?;
            }
            let key = match (cache, triangles.len() >= COOKED_CACHE_MIN_TRIANGLES) {
                (Some(_), true) => match cooked_cache_key(shape, s) {
                    Ok(key) => Some(key),
                    Err(error) => {
                        tracing::warn!(
                            "physics cooked-shape cache key failed ({error}); rebuilding"
                        );
                        None
                    }
                },
                _ => None,
            };
            let cached = match (cache, key) {
                (Some(cache), Some(key)) => match cache.load(&key) {
                    Ok(shape) => shape,
                    Err(error) => {
                        tracing::warn!(
                            "physics cooked-shape cache read failed ({error}); rebuilding"
                        );
                        None
                    }
                },
                _ => None,
            };
            let mesh = if let Some(mesh) = cached {
                mesh
            } else {
                let verts = vertices.iter().map(p).collect::<Result<Vec<_>, _>>()?;
                let mesh = SharedShape::trimesh(verts, triangles.clone())
                    .map_err(|e| ConvertError::BadTriMesh(e.to_string()))?;
                if let (Some(cache), Some(key)) = (cache, key) {
                    if let Err(error) = cache.store(&key, &mesh) {
                        tracing::warn!("physics cooked-shape cache write failed ({error})");
                    }
                }
                mesh
            };
            (mesh, materials.as_slice().into())
        }
        Shape::Compound { .. } => unreachable!("compounds are flattened by `leaves`"),
    })
}

fn cooked_cache_key(shape: &Shape, scale: f32) -> Result<[u8; 32], String> {
    let input = postcard::to_allocvec(&(
        COOKED_CACHE_KEY_VERSION,
        rapier3d::VERSION,
        scale.to_bits(),
        shape,
    ))
    .map_err(|e| e.to_string())?;
    Ok(fnv_util::sha256::digest(&input))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rapier3d::parry::query::Ray;

    fn rz(a: f32) -> [f32; 9] {
        let (s, c) = a.sin_cos();
        [c, -s, 0.0, s, c, 0.0, 0.0, 0.0, 1.0]
    }

    #[test]
    fn pose_matches_iso() {
        let iso = Iso { translation: [3.0, -2.0, 7.0], rotation: rz(0.7) };
        let p = pose(&iso, 1.0).unwrap();
        for q in [[1.0, 0.0, 0.0], [0.5, -4.0, 2.0]] {
            let a = arr3(p * vec3(q));
            let b = iso.apply(q);
            for i in 0..3 {
                assert!((a[i] - b[i]).abs() < 1e-5, "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn rejects_reflection_and_shear() {
        assert!(rotation(&[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0]).is_err());
        assert!(rotation(&[1.0, 0.1, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]).is_err());
        assert!(rotation(&rz(2.0)).is_ok());
    }

    #[test]
    fn compound_flattens_and_scales() {
        let shape = Shape::Compound {
            children: vec![
                (Iso { translation: [10.0, 0.0, 0.0], rotation: Iso::IDENTITY.rotation }, Shape::Sphere { radius: 2.0 }),
                (
                    Iso::IDENTITY,
                    Shape::Compound {
                        children: vec![(
                            Iso { translation: [0.0, 5.0, 0.0], rotation: rz(1.0) },
                            Shape::Box { half_extents: [1.0, 2.0, 3.0] },
                        )],
                    },
                ),
                (Iso::IDENTITY, Shape::ConvexHull { points: vec![[1.0; 3]; 4] }),
            ],
        };
        let (mut out, mut errs) = (Vec::new(), Vec::new());
        leaves(&shape, &Iso::IDENTITY, 2.0, &mut out, &mut errs);
        assert_eq!(out.len(), 2);
        assert_eq!(errs, vec![ConvertError::DegenerateHull(4)]);
        assert_eq!(out[0].pose.translation, Vector::new(20.0, 0.0, 0.0));
        assert_eq!(out[0].shape.as_ball().unwrap().radius, 4.0);
        assert_eq!(out[1].pose.translation, Vector::new(0.0, 10.0, 0.0));
        assert_eq!(out[1].shape.as_cuboid().unwrap().half_extents, Vector::new(2.0, 4.0, 6.0));
    }

    #[test]
    fn trimesh_keeps_materials_and_checks_indices() {
        let v = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let ok = Shape::TriMesh { vertices: v.clone(), triangles: vec![[0, 1, 2]], materials: vec![7] };
        let bad = Shape::TriMesh { vertices: v, triangles: vec![[0, 1, 3]], materials: vec![7] };
        let (mut out, mut errs) = (Vec::new(), Vec::new());
        leaves(&ok, &Iso::IDENTITY, 1.0, &mut out, &mut errs);
        leaves(&bad, &Iso::IDENTITY, 1.0, &mut out, &mut errs);
        assert_eq!(out.len(), 1);
        assert_eq!(&*out[0].materials, &[7]);
        assert_eq!(errs, vec![ConvertError::BadIndex]);
    }

    #[test]
    fn cooked_shape_key_tracks_source_geometry_and_scale() {
        let shape = Shape::TriMesh {
            vertices: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            triangles: vec![[0, 1, 2]],
            materials: vec![7],
        };
        let key = cooked_cache_key(&shape, 1.0).unwrap();
        let scaled = cooked_cache_key(&shape, 2.0).unwrap();
        let changed = Shape::TriMesh {
            vertices: vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            triangles: vec![[0, 1, 2]],
            materials: vec![7],
        };
        assert_ne!(key, scaled);
        assert_ne!(key, cooked_cache_key(&changed, 1.0).unwrap());
    }

    #[test]
    fn cooked_cache_hit_preserves_triangle_mesh_conversion() {
        let mut vertices = Vec::with_capacity(COOKED_CACHE_MIN_TRIANGLES * 3);
        let mut triangles = Vec::with_capacity(COOKED_CACHE_MIN_TRIANGLES);
        for i in 0..COOKED_CACHE_MIN_TRIANGLES {
            let x = i as f32 * 2.0;
            let base = vertices.len() as u32;
            vertices.extend([[x, 0.0, 0.0], [x + 1.0, 0.0, 0.0], [x, 1.0, 0.0]]);
            triangles.push([base, base + 1, base + 2]);
        }
        let source = Shape::TriMesh {
            vertices,
            triangles,
            materials: vec![11; COOKED_CACHE_MIN_TRIANGLES],
        };
        let key = cooked_cache_key(&source, 1.0).unwrap();
        let cache = CookedShapeCache::open(std::path::Path::new(":memory:")).unwrap();
        let (original, materials) = leaf_shape(&source, 1.0, None).unwrap();
        assert!(cache.store(&key, &original).unwrap());

        let (loaded, loaded_materials) = leaf_shape(&source, 1.0, Some(&cache)).unwrap();
        assert_eq!(loaded.compute_local_aabb(), original.compute_local_aabb());
        assert_eq!(
            loaded.as_trimesh().unwrap().num_triangles(),
            COOKED_CACHE_MIN_TRIANGLES
        );
        assert_eq!(loaded_materials, materials);
        let ray = Ray::new(Vector::new(0.25, 0.25, 1.0), Vector::new(0.0, 0.0, -1.0));
        let original_hit = original
            .cast_ray_and_get_normal(&Pose::identity(), &ray, 10.0, true)
            .unwrap();
        let loaded_hit = loaded
            .cast_ray_and_get_normal(&Pose::identity(), &ray, 10.0, true)
            .unwrap();
        assert_eq!(loaded_hit.time_of_impact, original_hit.time_of_impact);
        assert_eq!(loaded_hit.normal, original_hit.normal);
    }

    #[test]
    fn shared_leaves_are_built_once_per_shape_and_scale() {
        let v = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let mesh = Arc::new(Shape::TriMesh { vertices: v, triangles: vec![[0, 1, 2]], materials: vec![7] });
        let shape = Arc::new(Shape::Compound { children: vec![(Iso::IDENTITY, (*mesh).clone()), (Iso::IDENTITY, Shape::Sphere { radius: 2.0 })] });
        let get = |s: &Arc<Shape>, scale: f32| {
            let (mut out, mut errs) = (Vec::new(), Vec::new());
            shared_leaves(s, scale, &mut out, &mut errs);
            (out, errs)
        };
        let (a, _) = get(&shape, 2.0);
        let (b, _) = get(&shape, 2.0);
        let (c, _) = get(&shape, 3.0);
        assert_eq!(a.len(), 2);
        // The same rapier shapes and codes for the same shape and scale, new ones for another.
        assert!(std::ptr::eq(a[0].shape.as_ref() as *const _ as *const u8, b[0].shape.as_ref() as *const _ as *const u8));
        assert!(Arc::ptr_eq(&a[0].materials, &b[0].materials));
        assert!(!std::ptr::eq(a[0].shape.as_ref() as *const _ as *const u8, c[0].shape.as_ref() as *const _ as *const u8));
        // What `leaves` makes.
        let (mut plain, mut errs) = (Vec::new(), Vec::new());
        leaves(&shape, &Iso::IDENTITY, 2.0, &mut plain, &mut errs);
        assert!(errs.is_empty());
        for (x, y) in a.iter().zip(&plain) {
            assert_eq!(x.pose, y.pose);
            assert_eq!(x.materials, y.materials);
            assert_eq!(x.shape.compute_local_aabb(), y.shape.compute_local_aabb());
        }
        // An equal shape in another allocation is not taken for this one.
        let (d, _) = get(&Arc::new((*shape).clone()), 2.0);
        assert!(!std::ptr::eq(a[0].shape.as_ref() as *const _ as *const u8, d[0].shape.as_ref() as *const _ as *const u8));
    }

    #[test]
    fn retained_leaf_cache_reuses_recent_shapes_and_obeys_both_bounds() {
        let mut cache = LeafCache::new(1, 1);
        let first = Arc::new(Shape::Sphere { radius: 1.0 });
        let first_key = (Arc::as_ptr(&first) as usize, 1.0f32.to_bits());
        let (mut first_leaves, mut errors) = (Vec::new(), Vec::new());
        leaves(&first, &Iso::IDENTITY, 1.0, &mut first_leaves, &mut errors);
        let converted = Arc::downgrade(&first_leaves[0].shape.0);
        cache.retain(
            first_key,
            Arc::clone(&first),
            first_leaves,
            errors,
            retention_weight(&first),
        );

        let (cached, _) = cache.get(first_key, &first).unwrap();
        assert!(Arc::ptr_eq(
            &converted.upgrade().unwrap(),
            &cached[0].shape.0
        ));
        drop(cached);

        let too_large = Arc::new(Shape::Compound {
            children: vec![
                (Iso::IDENTITY, Shape::Sphere { radius: 1.0 }),
                (Iso::IDENTITY, Shape::Sphere { radius: 2.0 }),
            ],
        });
        let too_large_key = (Arc::as_ptr(&too_large) as usize, 1.0f32.to_bits());
        let (mut large_leaves, mut errors) = (Vec::new(), Vec::new());
        leaves(
            &too_large,
            &Iso::IDENTITY,
            1.0,
            &mut large_leaves,
            &mut errors,
        );
        cache.retain(
            too_large_key,
            Arc::clone(&too_large),
            large_leaves,
            errors,
            retention_weight(&too_large),
        );
        assert!(cache.get(first_key, &first).is_some());

        let second = Arc::new(Shape::Sphere { radius: 3.0 });
        let second_key = (Arc::as_ptr(&second) as usize, 1.0f32.to_bits());
        let (mut second_leaves, mut errors) = (Vec::new(), Vec::new());
        leaves(
            &second,
            &Iso::IDENTITY,
            1.0,
            &mut second_leaves,
            &mut errors,
        );
        cache.retain(
            second_key,
            Arc::clone(&second),
            second_leaves,
            errors,
            retention_weight(&second),
        );
        assert!(cache.get(first_key, &first).is_none());
        assert!(cache.get(second_key, &second).is_some());
        assert_eq!(converted.strong_count(), 0);
    }
}
