use crate::*;

pub unsafe fn create_texture_image_view(
    device: &Device,
    data: &mut AppData
) -> Result<()> {
    data.texture_image_view = create_image_view(
        device, 
        data.texture_image, 
        vk::Format::R8G8B8A8_SRGB,
        vk::ImageAspectFlags::COLOR
    )?;
    
    Ok(())
}

pub unsafe fn create_image_view(
    device: &Device,
    image: vk::Image,
    format: vk::Format,
    aspects: vk::ImageAspectFlags
) -> Result<vk::ImageView> {
    let subresource_range = vk::ImageSubresourceRange::builder()
        .aspect_mask(aspects)
        .base_mip_level(0)
        .level_count(1)
        .base_array_layer(0)
        .layer_count(1);
    
    let info = vk::ImageViewCreateInfo::builder()
        .image(image)
        .view_type(vk::ImageViewType::_2D)
        .format(format)
        .subresource_range(subresource_range);
    
    Ok(device.create_image_view(&info, None)?)
}