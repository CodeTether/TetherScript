//! Begin a render pass with a deterministic opaque background and depth=1.
use super::*;
pub(super) fn pass(t: &Transfer<'_>, target: &Targets<'_>) {
    let clears = [
        vk::ClearValue {
            color: vk::ClearColorValue {
                float32: [0.025, 0.035, 0.055, 1.],
            },
        },
        vk::ClearValue {
            depth_stencil: vk::ClearDepthStencilValue {
                depth: 1.,
                stencil: 0,
            },
        },
    ];
    let info = vk::RenderPassBeginInfo::default()
        .render_pass(target.pass)
        .framebuffer(target.frame)
        .render_area(vk::Rect2D {
            offset: vk::Offset2D { x: 0, y: 0 },
            extent: vk::Extent2D {
                width: target.width,
                height: target.height,
            },
        })
        .clear_values(&clears);
    unsafe {
        t.device
            .raw
            .cmd_begin_render_pass(t.command, &info, vk::SubpassContents::INLINE);
    }
}
