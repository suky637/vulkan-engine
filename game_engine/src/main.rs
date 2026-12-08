mod component;
use component::Component;
mod components;
mod game_object;

use render_engine;

fn main() {
    let mut comp =
        components::hello_world::HelloWorldComponent::new(String::from("Hello from entities !"));
    let mut game_object = game_object::GameObject {
        ..Default::default()
    };

    game_object.add_component(Box::new(comp));

    game_object.start();
    //_ = render_engine::main();
}
