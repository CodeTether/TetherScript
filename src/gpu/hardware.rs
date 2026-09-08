//! Hardware classification is explicit; CPU/software devices never qualify.
use ash::vk;

pub(super) fn eligible(kind: vk::PhysicalDeviceType) -> bool {
    matches!(
        kind,
        vk::PhysicalDeviceType::DISCRETE_GPU
            | vk::PhysicalDeviceType::INTEGRATED_GPU
            | vk::PhysicalDeviceType::VIRTUAL_GPU
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cpu_and_unknown_devices_are_not_hardware_fallbacks() {
        assert!(!eligible(vk::PhysicalDeviceType::CPU));
        assert!(!eligible(vk::PhysicalDeviceType::OTHER));
        assert!(eligible(vk::PhysicalDeviceType::DISCRETE_GPU));
        assert!(eligible(vk::PhysicalDeviceType::INTEGRATED_GPU));
        assert!(eligible(vk::PhysicalDeviceType::VIRTUAL_GPU));
    }
}
