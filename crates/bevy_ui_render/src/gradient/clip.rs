//! Keep the original triangles for radial gradients. Cutting a rotated quad
//! changes interpolation enough to flip coverage at rounded border edges.
//! Each draw references its own range of inward-facing planes in a shared
//! float texture. WebGL2 can fetch texels without storage buffers or filtering.

use bevy_math::{Affine2, Rect, Vec2, Vec4};
use bevy_render::{
    render_resource::*,
    renderer::{RenderDevice, RenderQueue},
};
use bevy_ui::CalculatedClip;

// Stored as exact integers in the fourth float. Keep in sync with gradient.wesl.
const CLIP_EDGE_END: u32 = 1;
const CLIP_EDGE_EXCLUSIVE: u32 = 2;

#[derive(Default)]
pub(super) struct ClipEdges {
    planes: Vec<Vec4>,
    texture: Option<Texture>,
    limit: u32,
    warned: bool,
}

#[derive(Debug, PartialEq)]
pub(super) enum DrawClip {
    Full,
    Edges(f32),
    Polygon,
}

impl ClipEdges {
    pub(super) fn begin_frame(&mut self, limit: u32) {
        self.limit = limit;
        self.planes.clear();
    }

    pub(super) fn prepare(
        &mut self,
        clip: &CalculatedClip,
        transform: Affine2,
        half_size: Vec2,
        positions: [Vec2; 4],
    ) -> Option<(DrawClip, Option<Rect>)> {
        let checkpoint = self.planes.len();
        let draw = self.append(clip, transform, half_size)?;
        let scissor = if matches!(draw, DrawClip::Edges(_)) {
            // Individual ancestors can each cut the quad while their
            // intersection is empty. Only visible draws own texture entries.
            let Some(bounds) = super::clip_bounds(clip, positions) else {
                self.planes.truncate(checkpoint);
                return None;
            };
            let area = (positions[1] - positions[0])
                .perp_dot(positions[3] - positions[0])
                .abs();
            (bounds.area() * 2. < area).then_some(bounds)
        } else {
            None
        };
        Some((draw, scissor))
    }

    /// None rejects the draw. Each plane stores (normal.xy, bias, flags).
    /// Flag bit 0 ends a list and bit 1 excludes the edge itself.
    fn append(
        &mut self,
        clip: &CalculatedClip,
        transform: Affine2,
        half_size: Vec2,
    ) -> Option<DrawClip> {
        let start = self.planes.len();
        for region in clip.rects()? {
            // Express the ancestor bounds in the same local coordinates as
            // the interpolated point. No viewport or pixel scale correction.
            let map = region.world_to_clip_local * transform;
            for axis in 0..2 {
                let row = map.matrix2.row(axis);
                let center = map.translation[axis];
                let extent = row.abs().dot(half_size);
                let min = region.rect.min[axis];
                let max = region.rect.max[axis];
                if min >= max || center + extent <= min || center - extent >= max {
                    self.planes.truncate(start);
                    return None;
                }
                // Resolve ties in screen space so reflected and adjacent
                // rectangles agree on which one owns the shared edge.
                let normal = region.world_to_clip_local.matrix2.row(axis);
                let min_inclusive = normal.y > 0. || (normal.y == 0. && normal.x > 0.);
                for (n, bias, inclusive) in [
                    (row, center - min, min_inclusive),
                    (-row, max - center, !min_inclusive),
                ] {
                    if bias >= extent {
                        continue;
                    }
                    if self.planes.len() >= capacity(self.limit) {
                        self.planes.truncate(start);
                        if !self.warned {
                            tracing::warn!("Gradient clip texture capacity exceeded, using polygon clipping for overflow draws");
                            self.warned = true;
                        }
                        return Some(DrawClip::Polygon);
                    }
                    let flags = if inclusive { 0 } else { CLIP_EDGE_EXCLUSIVE };
                    self.planes.push(Vec4::new(n.x, n.y, bias, flags as f32));
                }
            }
        }
        if self.planes.len() == start {
            return Some(DrawClip::Full);
        }
        self.planes.last_mut().unwrap().w += CLIP_EDGE_END as f32;
        // The capacity check guarantees an exact one-based f32 index.
        Some(DrawClip::Edges((start + 1) as f32))
    }

    pub(super) fn upload(&mut self, device: &RenderDevice, queue: &RenderQueue) -> TextureView {
        let count = self.planes.len();
        let (width, height) = table_size(count, self.limit).expect("append bounds the edge table");
        if self
            .texture
            .as_ref()
            .is_none_or(|t| t.width() < width || t.height() < height)
        {
            self.texture = Some(device.create_texture(&TextureDescriptor {
                label: Some("gradient clip edges"),
                size: Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba32Float,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
            }));
        }
        let texture = self.texture.as_ref().unwrap();
        if count > 0 {
            let height = (count as u32).div_ceil(width);
            self.planes.resize((width * height) as usize, Vec4::ZERO);
            queue.write_texture(
                texture.as_image_copy(),
                bytemuck::cast_slice(&self.planes),
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 16),
                    rows_per_image: None,
                },
                Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
            );
        }
        texture.create_view(&TextureViewDescriptor::default())
    }
}

// The shader reads one-based indices from a float vertex attribute.
fn capacity(limit: u32) -> usize {
    limit.saturating_mul(limit).min(1 << f32::MANTISSA_DIGITS) as usize
}

fn table_size(count: usize, limit: u32) -> Option<(u32, u32)> {
    if limit == 0 || count > capacity(limit) {
        return None;
    }
    let count = count as u32;
    let width = count.next_power_of_two().min(limit);
    let height = count.div_ceil(width).next_power_of_two().min(limit);
    Some((width, height))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_and_reflected_clips_match_world_space_membership() {
        let mut edges = ClipEdges::default();
        edges.begin_frame(4096);
        let mut clip = CalculatedClip::default();
        let half = Vec2::splat(100.);
        let transform =
            Affine2::from_scale_angle_translation(Vec2::new(-1., 2.), 0.3, Vec2::new(8., -3.));
        clip.push_rect(
            Rect::new(-500., -500., 500., 500.),
            Affine2::from_translation(Vec2::splat(0.25)),
        );
        assert_eq!(edges.append(&clip, transform, half), Some(DrawClip::Full));
        for i in 0..8 {
            clip.push_rect(
                Rect::new(-50., -50., 50., 50.),
                Affine2::from_angle(i as f32 * 0.15),
            );
        }
        assert_eq!(
            edges.append(&clip, transform, half),
            Some(DrawClip::Edges(1.))
        );
        assert_eq!(edges.planes.len(), 32);
        for x in -60..60 {
            for y in -30..30 {
                let p = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
                let inside = edges
                    .planes
                    .iter()
                    .all(|e| e.x * p.x + e.y * p.y + e.z >= 0.);
                assert_eq!(inside, clip.contains_point(transform.transform_point2(p)));
            }
        }
        assert_eq!(
            edges.append(&clip, transform, half),
            Some(DrawClip::Edges(33.))
        );
        assert!(edges
            .planes
            .iter()
            .enumerate()
            .all(|(i, e)| (e.w as u32 & CLIP_EDGE_END != 0) == (i % 32 == 31)));
    }

    #[test]
    fn reflected_minimum_and_maximum_share_one_boundary() {
        for scale in [1., -1.] {
            let map = Affine2::from_scale(Vec2::new(scale, 1.));
            let mut edges = ClipEdges::default();
            edges.begin_frame(8);
            for (lo, hi) in [(-1., 0.), (0., 1.)] {
                let mut clip = CalculatedClip::default();
                clip.push_rect(Rect::new(lo, -1., hi, 1.), map);
                edges.append(&clip, Affine2::IDENTITY, Vec2::ONE).unwrap();
            }
            assert_eq!(edges.planes.len(), 2);
            for edge in edges.planes {
                // In screen space the left edge owns its boundary.
                assert_eq!(edge.w as u32 & CLIP_EDGE_EXCLUSIVE == 0, edge.x > 0.);
            }
        }
    }

    #[test]
    fn edge_table_capacity() {
        assert_eq!(table_size(9, 3), Some((3, 3)));
        assert_eq!(table_size(10, 3), None);
        assert!(table_size(1 << 24, 16384).is_some());
        assert_eq!(table_size((1 << 24) + 1, 16384), None);
        assert_eq!(table_size(usize::MAX, 16384), None);
    }

    #[test]
    fn empty_intersections_do_not_consume_edge_capacity() {
        let mut edges = ClipEdges::default();
        edges.begin_frame(2);
        let positions = [
            Vec2::NEG_ONE,
            Vec2::new(1., -1.),
            Vec2::ONE,
            Vec2::new(-1., 1.),
        ];
        let mut visible = CalculatedClip::default();
        visible.push_rect(Rect::new(-1., -1., 0., 1.), Affine2::IDENTITY);
        let mut empty = visible.clone();
        empty.push_rect(Rect::new(0., -1., 1., 1.), Affine2::IDENTITY);
        let prepare = |edges: &mut ClipEdges, clip: &CalculatedClip| {
            edges.prepare(clip, Affine2::IDENTITY, Vec2::ONE, positions)
        };
        assert_eq!(
            prepare(&mut edges, &visible).unwrap().0,
            DrawClip::Edges(1.)
        );
        let first = edges.planes.clone();
        for _ in 0..8 {
            assert_eq!(prepare(&mut edges, &empty), None);
            assert_eq!(edges.planes, first);
        }
        assert_eq!(
            prepare(&mut edges, &visible).unwrap().0,
            DrawClip::Edges(2.)
        );
        assert!(!edges.warned);
    }

    #[test]
    fn overflow_preserves_earlier_lists_and_recovers_next_frame() {
        let mut edges = ClipEdges::default();
        edges.begin_frame(2);
        let mut clip = CalculatedClip::default();
        clip.push_rect(Rect::new(-1., -1., 0., 1.), Affine2::IDENTITY);
        assert_eq!(
            edges.append(&clip, Affine2::IDENTITY, Vec2::ONE),
            Some(DrawClip::Edges(1.))
        );
        let first = edges.planes.clone();
        assert_eq!(
            edges.append(&clip, Affine2::IDENTITY, Vec2::splat(2.)),
            Some(DrawClip::Polygon)
        );
        assert_eq!(edges.planes, first);
        edges.begin_frame(2);
        assert_eq!(
            edges.append(&clip, Affine2::IDENTITY, Vec2::splat(2.)),
            Some(DrawClip::Edges(1.))
        );
        assert_eq!(edges.planes.len(), 4);
    }

    #[test]
    fn rejection_discards_only_pending_edges() {
        let mut edges = ClipEdges::default();
        edges.begin_frame(4096);
        let mut clip = CalculatedClip::default();
        clip.push_rect(Rect::new(-1., -1., 0., 1.), Affine2::IDENTITY);
        assert_eq!(
            edges.append(&clip, Affine2::IDENTITY, Vec2::ONE),
            Some(DrawClip::Edges(1.))
        );
        clip.push_rect(Rect::new(3., 3., 5., 5.), Affine2::IDENTITY);
        assert_eq!(edges.append(&clip, Affine2::IDENTITY, Vec2::ONE), None);
        assert_eq!(edges.planes.len(), 1);
        edges.begin_frame(4096);
        assert_eq!(
            edges.append(&CalculatedClip::FullyClipped, Affine2::IDENTITY, Vec2::ONE),
            None
        );
        assert!(edges.planes.is_empty());
    }
}
