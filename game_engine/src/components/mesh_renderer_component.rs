use crate::landeria_engine::*;

#[component/*(generate_constructor = false)*/]
pub struct MeshRendererComponent {
    /*pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    pub vertex_buffer: vk::Buffer,
    pub vertex_buffer_memory: vk::DeviceMemory,
    pub index_buffer: vk::Buffer,
    pub index_buffer_memory: vk::DeviceMemory,

    pub mip_levels: u32,
    pub texture_image: vk::Image,
    pub texture_image_memory: vk::DeviceMemory,
    pub texture_image_view: vk::ImageView,
    pub texture_sampler: vk::Sampler,

    pub depth_image: vk::Image,
    pub depth_image_memory: vk::DeviceMemory,
    pub depth_image_view: vk::ImageView,*/
}

/*
impl MeshRendererComponent {
    #[component_constructor]
    pub fn create(obj_path: &str, image_path: &str) -> MeshRendererComponent {
        MeshRendererComponent { component_id, active = false }
    }
}*/

impl Component for MeshRendererComponent {
    fn start(&mut self) {}

    fn update(&mut self) {}

    fn destroy(&mut self) {}
}
