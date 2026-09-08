//! Owned viewport arrays outlive pipeline creation.
use ash::vk;
pub(super) fn arrays(width: u32, height: u32) -> ([vk::Viewport; 1], [vk::Rect2D; 1]) {
    (
        [vk::Viewport {
            x: 0.,
            y: 0.,
            width: width as f32,
            height: height as f32,
            min_depth: 0.,
            max_depth: 1.,
        }],
        [vk::Rect2D {
            offset: vk::Offset2D { x: 0, y: 0 },
            extent: vk::Extent2D { width, height },
        }],
    )
}
