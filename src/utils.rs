use crate::*;
use std::env::args;

pub unsafe fn get_memory_type_index(
    instance: &Instance,
    data: &AppData,
    properties: vk::MemoryPropertyFlags,
    requirements: vk::MemoryRequirements,
) -> Result<u32> {
    let memory = instance.get_physical_device_memory_properties(data.physical_device);

    (0..memory.memory_type_count)
        .find(|i| {
            let suitable = (requirements.memory_type_bits & (1 << i)) != 0;
            let memory_type = memory.memory_types[*i as usize];
            suitable && memory_type.property_flags.contains(properties)
        })
        .ok_or_else(|| anyhow!("Failed to find suitable memory type."))
}

pub fn handle_texture() -> String {
    const DEFAULT_TEX: &str = "resources/texture.png";
    let args = args().collect::<Vec<String>>();
    
    if args.len() <= 1 {
        return String::from(DEFAULT_TEX);
    }
    
    let candidate = args[1].clone();
    let p = candidate.split('.').collect::<Vec<&str>>();
    if p.len() < 2 ||  p[1] != "png" {
        return String::from(DEFAULT_TEX);
    }
    
    String::from("resources/".to_string() + candidate.as_str())
}