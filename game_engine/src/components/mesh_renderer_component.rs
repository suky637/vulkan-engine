use std::default;

use crate::{game_object::GameObject, landeria_engine::*};
use render_engine::*;

#[component(generate_constructor = false)]
pub struct MeshRendererComponent {
    pub vertices: Vec<Vertex>,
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
}

impl MeshRendererComponent {
    #[component_constructor]
    pub fn create(obj_path: &str, image_path: &str, app: &mut App) -> MeshRendererComponent {
        let (texture_image, texture_image_memory) = create_texture_image(app, image_path).unwrap();
        let texture_image_view = create_texture_image_view(app, texture_image).unwrap();
        let texture_sampler = create_texture_sampler(app).unwrap();

        let (vertices, indices) = load_model(obj_path).unwrap();
        let (vertex_buffer, vertex_buffer_memory) = create_vertex_buffer(app, &vertices).unwrap();
        let (index_buffer, index_buffer_memory) = create_index_buffer(app, &indices).unwrap();

        let mut draw_call = DrawCall {
            vertex_buffer,
            index_buffer,
            size: indices.len() as u32,
            mip_levels: 0,
            texture_image_view: texture_image_view,
            texture_sampler: texture_sampler,
            ..Default::default()
        };

        unsafe { create_descriptor_set(&mut draw_call, app).unwrap() };

        app.data.static_drawcalls.push(draw_call);

        MeshRendererComponent {
            vertices,
            indices,
            vertex_buffer,
            vertex_buffer_memory,
            index_buffer,
            index_buffer_memory,
            mip_levels: 0,
            texture_image,
            texture_image_memory,
            texture_image_view,
            texture_sampler,
            active,
        }
    }
}

impl Component for MeshRendererComponent {
    fn start(&mut self) {
        //println!("{:?}", self.vertices);
    }

    fn update(&mut self, game_object: &mut GameObject) {
        // I genuently do not know how tf I move the game object's transform into the thing
    }

    fn destroy(&mut self) {}
}
