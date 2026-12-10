//mod component;
//mod components;
//mod game_object;

use engine_macros::*;
use render_engine;
use std::boxed::Box;

initialize_components!();

trait Component {
    fn start(&mut self);
}

#[component]
#[derive(Default)]
struct HelloWorldComponent {
    message: String,
}

#[component]
struct TestComponent {
    my_field: u8,
    second_field: String
}

impl HelloWorldComponent {
    fn new(message: String) -> HelloWorldComponent {
        HelloWorldComponent {
            message,
            ..Default::default()
        }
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

fn main() {
    let mut game_object = GameObject {
        ..Default::default()
    };

    game_object.add_component(HelloWorldComponent::create(
        String::from("Hello from entities !"),
    ).boxed());

    game_object.start();
    //_ = render_engine::main();

    let count = COMPONENT_ID_COUNTER.count();
}
