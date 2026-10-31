//! Release resources on success and partial construction failure alike.
use super::*;
impl Drop for Kernel<'_> {
    fn drop(&mut self) {
        unsafe {
            self.device.raw.destroy_pipeline(self.raw, None);
            self.device.raw.destroy_pipeline_layout(self.layout, None);
            self.device.raw.destroy_descriptor_pool(self.pool, None);
            self.device
                .raw
                .destroy_descriptor_set_layout(self.set_layout, None);
            self.device.raw.destroy_shader_module(self.module, None);
        }
    }
}
