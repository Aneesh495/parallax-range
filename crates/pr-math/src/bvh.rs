use crate::geom::{Aabb, Segment, SweepHit, swept_sphere_aabb};
use serde::{Deserialize, Serialize};

/// Leaf payload paired with an axis-aligned bounding box inside a static BVH.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BvhEntry {
    pub id: usize,
    pub bounds: Aabb,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
enum BvhNodeKind {
    Leaf { start: usize, count: usize },
    Interior { left: usize, right: usize },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct BvhNode {
    bounds: Aabb,
    kind: BvhNodeKind,
}

/// Binary Bounding Volume Hierarchy accelerating static obstacle/spire ray and swept-sphere queries.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StaticBvh {
    entries: Vec<BvhEntry>,
    nodes: Vec<BvhNode>,
}

impl StaticBvh {
    pub fn build(mut entries: Vec<BvhEntry>) -> Self {
        if entries.is_empty() {
            return Self::default();
        }
        let mut nodes = Vec::with_capacity(entries.len() * 2);
        let len = entries.len();
        build_recursive(&mut entries, &mut nodes, 0, len);
        Self { entries, nodes }
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Queries the earliest swept-sphere hit along `seg` against all indexed AABBs.
    pub fn sweep_earliest(&self, seg: Segment, radius: f64) -> Option<(usize, SweepHit)> {
        if self.nodes.is_empty() {
            return None;
        }
        let seg_bounds = Aabb::new(seg.start.min(seg.end), seg.start.max(seg.end)).expand(radius + 1e-4);
        let mut stack = Vec::with_capacity(32);
        stack.push(0usize);
        let mut best: Option<(usize, SweepHit)> = None;

        while let Some(idx) = stack.pop() {
            let node = &self.nodes[idx];
            if !node.bounds.intersects_aabb(seg_bounds) {
                continue;
            }
            match node.kind {
                BvhNodeKind::Leaf { start, count } => {
                    for entry in &self.entries[start..start + count] {
                        if !entry.bounds.intersects_aabb(seg_bounds) {
                            continue;
                        }
                        if let Some(hit) = swept_sphere_aabb(seg, radius, entry.bounds) {
                            let take = match &best {
                                None => true,
                                Some((_, prev)) => hit.t < prev.t,
                            };
                            if take {
                                best = Some((entry.id, hit));
                            }
                        }
                    }
                }
                BvhNodeKind::Interior { left, right } => {
                    stack.push(left);
                    stack.push(right);
                }
            }
        }
        best
    }

    /// Collects all entry IDs intersecting a query AABB (e.g. frustum or player neighborhood).
    pub fn query_aabb(&self, query: Aabb) -> Vec<usize> {
        let mut out = Vec::new();
        if self.nodes.is_empty() {
            return out;
        }
        let mut stack = Vec::with_capacity(32);
        stack.push(0usize);
        while let Some(idx) = stack.pop() {
            let node = &self.nodes[idx];
            if !node.bounds.intersects_aabb(query) {
                continue;
            }
            match node.kind {
                BvhNodeKind::Leaf { start, count } => {
                    for entry in &self.entries[start..start + count] {
                        if entry.bounds.intersects_aabb(query) {
                            out.push(entry.id);
                        }
                    }
                }
                BvhNodeKind::Interior { left, right } => {
                    stack.push(left);
                    stack.push(right);
                }
            }
        }
        out
    }
}

fn union_bounds(entries: &[BvhEntry]) -> Aabb {
    let mut mn = entries[0].bounds.min;
    let mut mx = entries[0].bounds.max;
    for e in &entries[1..] {
        mn = mn.min(e.bounds.min);
        mx = mx.max(e.bounds.max);
    }
    Aabb::new(mn, mx)
}

fn build_recursive(entries: &mut [BvhEntry], nodes: &mut Vec<BvhNode>, start: usize, end: usize) -> usize {
    let slice = &mut entries[start..end];
    let bounds = union_bounds(slice);
    let count = end - start;
    if count <= 4 {
        let idx = nodes.len();
        nodes.push(BvhNode {
            bounds,
            kind: BvhNodeKind::Leaf { start, count },
        });
        return idx;
    }

    let extent = bounds.max - bounds.min;
    let axis = if extent.x >= extent.y && extent.x >= extent.z {
        0
    } else if extent.y >= extent.z {
        1
    } else {
        2
    };

    slice.sort_by(|a, b| {
        let ca = a.bounds.center();
        let cb = b.bounds.center();
        let va = match axis {
            0 => ca.x,
            1 => ca.y,
            _ => ca.z,
        };
        let vb = match axis {
            0 => cb.x,
            1 => cb.y,
            _ => cb.z,
        };
        va.partial_cmp(&vb).unwrap_or(std::cmp::Ordering::Equal)
    });

    let mid = start + count / 2;
    let node_idx = nodes.len();
    nodes.push(BvhNode {
        bounds,
        kind: BvhNodeKind::Leaf { start: 0, count: 0 },
    });
    let left = build_recursive(entries, nodes, start, mid);
    let right = build_recursive(entries, nodes, mid, end);
    nodes[node_idx].kind = BvhNodeKind::Interior { left, right };
    node_idx
}
