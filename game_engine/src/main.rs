mod component;
mod components;
mod game_object;
mod landeria_engine;
mod scene;

use landeria_engine::*;
use render_engine::{self, KEYBOARD_EVENTS, create_app, create_window};

use crate::{components::*, scene::Scene};

initialize_components!();

fn main() {
    let (event, window) = create_window("Hello, World", 1280, 720).unwrap();
    let mut app = create_app(&window);

    let mut scene = Scene::create(vec![
        game_object::GameObject::default()
            .init_component(PrintComponent::create(String::from("Hello, world!")).boxed()), /*.init_component(
                                                                                                MeshRendererComponent::create(
                                                                                                    "resources/viking_room.obj",
                                                                                                    "resources/viking_room.png",
                                                                                                    &mut app,
                                                                                                )
                                                                                                .boxed(),
                                                                                            ),*/
    ]);

    app.run(event, &window, || {
        println!("Length: {}", KEYBOARD_EVENTS.lock().unwrap().len());
        scene.update();
    })
    .unwrap();
}
