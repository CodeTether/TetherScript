//! Fixed core PBR vertex layout and opaque depth/raster state.
use ash::vk;
pub(super) const STRIDE: u32 = 80;
pub(super) fn binding() -> [vk::VertexInputBindingDescription; 1] {
    [vk::VertexInputBindingDescription::default()
        .binding(0)
        .stride(STRIDE)
        .input_rate(vk::VertexInputRate::VERTEX)]
}
pub(super) fn attributes() -> [vk::VertexInputAttributeDescription; 6] {
    let a = |location, format, offset| {
        vk::VertexInputAttributeDescription::default()
            .location(location)
            .binding(0)
            .format(format)
            .offset(offset)
    };
    [
        a(0, vk::Format::R32G32B32A32_SFLOAT, 0),
        a(1, vk::Format::R32G32B32A32_SFLOAT, 16),
        a(2, vk::Format::R32G32_SFLOAT, 32),
        a(3, vk::Format::R32G32B32_SFLOAT, 40),
        a(4, vk::Format::R32G32B32_SFLOAT, 52),
        a(5, vk::Format::R32G32B32A32_SFLOAT, 64),
    ]
}
pub(super) fn raster() -> vk::PipelineRasterizationStateCreateInfo<'static> {
    vk::PipelineRasterizationStateCreateInfo::default()
        .polygon_mode(vk::PolygonMode::FILL)
        .cull_mode(vk::CullModeFlags::NONE)
        .front_face(vk::FrontFace::COUNTER_CLOCKWISE)
        .line_width(1.)
}
pub(super) fn depth(blend: bool) -> vk::PipelineDepthStencilStateCreateInfo<'static> {
    vk::PipelineDepthStencilStateCreateInfo::default()
        .depth_test_enable(true)
        .depth_write_enable(!blend)
        .depth_compare_op(vk::CompareOp::LESS)
}
