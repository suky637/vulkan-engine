mod component;
mod components;
mod game_object;
mod landeria_engine;

use landeria_engine::*;

use render_engine;
use engine_helpers::*;
use std::{any::Any, boxed::Box};

use crate::components::PrintComponent;

initialize_components!();

#[component]
#[derive(Default, Debug)]
struct HelloWorldComponent {
    message: String,
}

#[component]
struct TestComponent {
    my_field: u8,
    second_field: String,
}

impl Component for HelloWorldComponent {
    fn start(&mut self) {
        println!("{}", self.message);
    }
}

fn main() {
    let mut game_object = game_object::GameObject::default();

    game_object.add_component(PrintComponent::create(String::from("Hello World!")).boxed());

    game_object.start();

    //_ = render_engine::main();

    /*for _ in 0..=3 {
        game_object.add_component(PrintComponent::create("Hello".to_string()).boxed());
    }
    game_object.print();
    println!("\n\n");

    //let v = game_object.remove_first_of(std::any::TypeId::of::<Box<dyn Component>>());
    let v = game_object.remove_first_of(PrintComponent::type_id());
    println!("{:?}", v);
    game_object.print();

    println!("\n\n");

    let v = game_object.remove_first_n_of(PrintComponent::type_id(), 10);
    println!("{:?}", v);
    game_object.print();

    let count = COMPONENT_ID_COUNTER.count();
    println!("{}", count);*/
}
