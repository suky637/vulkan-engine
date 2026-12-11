use crate::*;

///Verified ?
pub unsafe fn create_descriptor_pool(
    device: &Device,
    data: &mut AppData,
    max_objects: usize,
) -> Result<()> {
    let count = (data.swapchain_images.len() * max_objects) as u32;
    //let count = data.swapchain_images.len() as u32;
    let ubo_size = vk::DescriptorPoolSize::builder()
        .type_(vk::DescriptorType::UNIFORM_BUFFER)
        .descriptor_count(count);

    let sampler_size = vk::DescriptorPoolSize::builder()
        .type_(vk::DescriptorType::COMBINED_IMAGE_SAMPLER)
        .descriptor_count(count);

    let pool_sizes = &[ubo_size, sampler_size];
    let info = vk::DescriptorPoolCreateInfo::builder()
        .pool_sizes(pool_sizes)
        .max_sets(count);

    data.descriptor_pool = device.create_descriptor_pool(&info, None)?;

    Ok(())
}
