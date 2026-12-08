use crate::*;

pub unsafe fn create_depth_objects(
    instance: &Instance,
    device: &Device,
    data: &mut AppData
) -> Result<()> {
    let format = get_depth_format(instance, data)?;
    let (depth_image, depth_image_memory) = create_image(
        instance,
        device,
        data,
        data.swapchain_extent.width,
        data.swapchain_extent.height,
        format,
        vk::ImageTiling::OPTIMAL,
        vk::ImageUsageFlags::DEPTH_STENCIL_ATTACHMENT,
        vk::MemoryPropertyFlags::DEVICE_LOCAL
    )?;
    
    data.depth_image = depth_image;
    data.depth_image_memory = depth_image_memory;
    
    // Image view
    
    data.depth_image_view = create_image_view(
        device, 
        data.depth_image, 
        format, 
        vk::ImageAspectFlags::DEPTH
    )?;
    
    transition_image_layout(
        device, 
        data, 
        data.depth_image, 
        format, 
        vk::ImageLayout::UNDEFINED, 
        vk::ImageLayout::DEPTH_STENCIL_ATTACHMENT_OPTIMAL
    )?;
    
    Ok(())
}