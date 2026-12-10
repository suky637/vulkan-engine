mod component;
mod components;
mod game_object;
mod landeria_engine;

use landeria_engine::*;
use render_engine::{self, create_app, create_window};

use crate::components::*;

initialize_components!();

fn main() {
    let mut game_object = game_object::GameObject::default();

    game_object.add_component(PrintComponent::create(String::from("Hello World!")).boxed());

    let (event, window) = create_window("Hello, World", 1280, 720).unwrap();
    let mut app = create_app(&window);

    app.run(event, &window).unwrap();
}
