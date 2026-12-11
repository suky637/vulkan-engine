use cgmath::{vec2, vec3};

use crate::*;
use std::{collections::HashMap, env::args, fs::File, io::BufReader, iter::empty};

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
    const DEFAULT_TEX: &str = "resources/viking_room.png";
    let args = args().collect::<Vec<String>>();

    if args.len() <= 1 {
        return String::from(DEFAULT_TEX);
    }

    let candidate = args[1].clone();
    let p = candidate.split('.').collect::<Vec<&str>>();
    if p.len() < 2 || p[1] != "png" {
        return String::from(DEFAULT_TEX);
    }

    String::from("resources/".to_string() + candidate.as_str())
}

pub fn load_model(path: &str) -> Result<(Vec<Vertex>, Vec<u32>)> {
    let mut vertices = Vec::<Vertex>::new();
    let mut indices = Vec::<u32>::new();

    let mut reader = BufReader::new(File::open("resources/viking_room.obj")?);
    let (models, _) = tobj::load_obj_buf(
        &mut reader,
        &tobj::LoadOptions {
            triangulate: true,
            ..Default::default()
        },
        |_| Ok(Default::default()),
    )?;

    let mut unique_vertices = HashMap::new();

    for model in models {
        for index in &model.mesh.indices {
            let pos_offset = (3 * index) as usize;
            let tex_coord_offset = (2 * index) as usize;

            let vertex = Vertex {
                pos: vec3(
                    model.mesh.positions[pos_offset],
                    model.mesh.positions[pos_offset + 1],
                    model.mesh.positions[pos_offset + 2],
                ),
                color: vec3(1.0, 1.0, 1.0),
                tex_coord: vec2(
                    model.mesh.texcoords[tex_coord_offset],
                    1.0 - model.mesh.texcoords[tex_coord_offset + 1],
                ),
            };

            if let Some(index) = unique_vertices.get(&vertex) {
                indices.push(*index as u32);
            } else {
                let index = vertices.len();
                unique_vertices.insert(vertex, index);
                vertices.push(vertex);
                indices.push(index as u32);
            }
        }
    }

    Ok((vertices, indices))
}

pub fn dep_load_model(data: &mut AppData) -> Result<()> {
    let (vertices, indices) = load_model("resources/viking_room.obj")?;

    data.vertices = vertices;
    data.indices = indices;

    Ok(())
}
