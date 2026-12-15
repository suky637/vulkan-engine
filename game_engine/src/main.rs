mod component;
mod components;
mod game_object;
mod landeria_engine;
mod scene;
mod transform;
mod sparse_set;
mod entity;

use landeria_engine::*;
use render_engine::{self, create_app, create_window};
use entity::Entity;

use crate::{components::*, scene::Scene};

engine_helpers::initialize_entities_simple!();


fn main() {
    let (event, window) = create_window("Hello, World", 1280, 720).unwrap();
    let mut app = create_app(&window);

    let mut scene = Scene::create(vec![
        game_object::GameObject::new()
            .init_component(PrintComponent::create(String::from("Hello, world!")).boxed())
            .init_component(
                MeshRendererComponent::create(
                    "resources/viking_room.obj",
                    "resources/viking_room.png",
                    &mut app,
                )
                .boxed(),
            ),
    ]);

    app.run(event, &window, || {
        scene.update();
    })
    .unwrap();
}
