use crate::*;
use std::ptr::copy_nonoverlapping as memcpy;

pub fn create_vertex_buffer(
    app: &mut App,
    vertices: &Vec<Vertex>,
) -> Result<(vk::Buffer, vk::DeviceMemory)> {
    let (vertex_buffer, vertex_buffer_memory) = unsafe {
        unsafe_create_vertex_buffer(&app.instance, &app.device, &mut app.data, vertices, false)?
    };
    Ok((vertex_buffer, vertex_buffer_memory))
}

pub fn dep_create_vertex_buffer(
    instance: &Instance,
    device: &Device,
    data: &mut AppData,
) -> Result<()> {
    let (vertex_buffer, vertex_buffer_memory) =
        unsafe { unsafe_create_vertex_buffer(instance, device, data, &Vec::new(), true)? };
    data.vertex_buffer = vertex_buffer;
    data.vertex_buffer_memory = vertex_buffer_memory;
    Ok(())
}

unsafe fn unsafe_create_vertex_buffer(
    instance: &Instance,
    device: &Device,
    data: &mut AppData,
    vertices: &Vec<Vertex>,
    depricated: bool,
) -> Result<(vk::Buffer, vk::DeviceMemory)> {
    let vts = if depricated { &data.vertices } else { vertices };
    let size = (size_of::<Vertex>() * vts.len()) as u64;

    let (staging_buffer, staging_buffer_memory) = create_buffer(
        instance,
        device,
        data,
        size,
        vk::BufferUsageFlags::TRANSFER_SRC,
        vk::MemoryPropertyFlags::HOST_COHERENT | vk::MemoryPropertyFlags::HOST_VISIBLE,
    )?;

    let memory = device.map_memory(staging_buffer_memory, 0, size, vk::MemoryMapFlags::empty())?;

    memcpy(vts.as_ptr(), memory.cast(), vts.len());
    device.unmap_memory(staging_buffer_memory);

    let (vertex_buffer, vertex_buffer_memory) = create_buffer(
        instance,
        device,
        data,
        size,
        vk::BufferUsageFlags::TRANSFER_DST | vk::BufferUsageFlags::VERTEX_BUFFER,
        vk::MemoryPropertyFlags::DEVICE_LOCAL,
    )?;

    let out_vertex_buffer = vertex_buffer;
    let out_vertex_buffer_memory = vertex_buffer_memory;

    copy_buffer(device, data, staging_buffer, vertex_buffer, size)?;

    device.destroy_buffer(staging_buffer, None);
    device.free_memory(staging_buffer_memory, None);

    Ok((out_vertex_buffer, out_vertex_buffer_memory))
}
