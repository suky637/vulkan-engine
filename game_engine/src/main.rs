mod component;
mod components;
mod game_object;

use render_engine;
<<<<<<< HEAD
use std::boxed::Box;

trait Component {
    fn start(&mut self);
}

#[derive(Default)]
struct HelloWorldComponent {
    message: String,
}

impl HelloWorldComponent {
    fn new(message: String) -> HelloWorldComponent {
        HelloWorldComponent { message }
    }
}

impl Component for HelloWorldComponent {
    fn start(&mut self) {
        println!("{}", self.message);
    }
}

#[derive(Default)]
struct GameObject {
    components: Vec<Box<dyn Component>>,
}

impl GameObject {
    fn start(&mut self) {
        for i in &mut self.components {
            i.start();
        }
    }
    fn add_component(&mut self, component: Box<dyn Component>) {
        self.components.push(component);
    }
}
=======
>>>>>>> 273581182e98123911f3ac7110ad43533a98b469

fn main() {
    let mut game_object = game_object::GameObject {
        ..Default::default()
    };

    game_object.add_component(Box::new(components::hello_world::HelloWorldComponent::new(
        String::from("Hello from entities !"),
    )));

    game_object.start();
    _ = render_engine::main();
}
