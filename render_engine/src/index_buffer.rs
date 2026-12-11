use crate::*;
use std::ptr::copy_nonoverlapping as memcpy;

pub fn create_index_buffer(app: &mut App) -> Result<(vk::Buffer, vk::DeviceMemory)> {
    let (index_buffer, index_buffer_memory) =
        unsafe { unsafe_create_index_buffer(&app.instance, &app.device, &mut app.data)? };
    Ok((index_buffer, index_buffer_memory))
}

pub fn dep_create_index_buffer(
    instance: &Instance,
    device: &Device,
    data: &mut AppData,
) -> Result<()> {
    let (index_buffer, index_buffer_memory) =
        unsafe { unsafe_create_index_buffer(instance, device, data)? };

    data.index_buffer = index_buffer;
    data.index_buffer_memory = index_buffer_memory;

    Ok(())
}

unsafe fn unsafe_create_index_buffer(
    instance: &Instance,
    device: &Device,
    data: &mut AppData,
) -> Result<(vk::Buffer, vk::DeviceMemory)> {
    let size = (size_of::<u32>() * data.indices.len()) as u64;

    let (staging_buffer, staging_buffer_memory) = create_buffer(
        instance,
        device,
        data,
        size,
        vk::BufferUsageFlags::TRANSFER_SRC,
        vk::MemoryPropertyFlags::HOST_COHERENT | vk::MemoryPropertyFlags::HOST_VISIBLE,
    )?;

    let memory = device.map_memory(staging_buffer_memory, 0, size, vk::MemoryMapFlags::empty())?;

    memcpy(data.indices.as_ptr(), memory.cast(), data.indices.len());

    device.unmap_memory(staging_buffer_memory);

    let (index_buffer, index_buffer_memory) = create_buffer(
        instance,
        device,
        data,
        size,
        vk::BufferUsageFlags::TRANSFER_DST | vk::BufferUsageFlags::INDEX_BUFFER,
        vk::MemoryPropertyFlags::DEVICE_LOCAL,
    )?;

    let out_index_buffer = index_buffer;
    let out_index_buffer_memory = index_buffer_memory;

    copy_buffer(device, data, staging_buffer, index_buffer, size)?;

    device.destroy_buffer(staging_buffer, None);
    device.free_memory(staging_buffer_memory, None);

    Ok((out_index_buffer, out_index_buffer_memory))
}
