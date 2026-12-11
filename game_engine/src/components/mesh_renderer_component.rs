use crate::landeria_engine::*;
use render_engine::*;

#[component(generate_constructor = false)]
pub struct MeshRendererComponent {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    /*// BUFFERS
    pub vertex_buffer: vk::Buffer,
    pub vertex_buffer_memory: vk::DeviceMemory,
    pub index_buffer: vk::Buffer,
    pub index_buffer_memory: vk::DeviceMemory,
    // ---
    pub descriptor_set_layout: vk::DescriptorSetLayout,
    pub uniform_buffers: Vec<vk::Buffer>,
    pub uniform_buffers_memory: Vec<vk::DeviceMemory>,
    pub descriptor_pool: vk::DescriptorPool,
    pub descriptor_sets: Vec<vk::DescriptorSet>,

    pub mip_levels: u32,
    pub texture_image: vk::Image,
    pub texture_image_memory: vk::DeviceMemory,
    pub texture_image_view: vk::ImageView,
    pub texture_sampler: vk::Sampler,

    pub depth_image: vk::Image,
    pub depth_image_memory: vk::DeviceMemory,
    pub depth_image_view: vk::ImageView,*/
}

impl MeshRendererComponent {
    #[component_constructor]
    pub fn create(obj_path: &str, image_path: &str, app: &App) -> MeshRendererComponent {
        let (vertices, indices) = load_model(obj_path).unwrap();

        MeshRendererComponent {
            vertices: vertices,
            indices: indices,
            component_id,
            active,
        }
    }
}

impl Component for MeshRendererComponent {
    fn start(&mut self) {
        //println!("{:?}", self.vertices);
    }

    fn update(&mut self) {}

    fn destroy(&mut self) {}
}
