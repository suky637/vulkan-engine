mod component;
mod components;
mod game_object;
mod landeria_engine;

use landeria_engine::*;

use render_engine;
<<<<<<< HEAD
use engine_helpers::*;
use std::{any::Any, boxed::Box};

initialize_components!();

trait Component: std::fmt::Debug + engine_helpers::TypeComp {
    fn start(&mut self);
}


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

#[derive(Default, Debug)]
struct GameObject {
    components: Vec<Box<dyn Component>>,
}

impl GameObject {
    ///Calls `start` for every `Component`.
    fn start(&mut self) {
        self.components.iter_mut().for_each(|c| c.start());
    }

    ///Removes the first component of `type_id`, returning `None` if none is found.
    fn remove_first_of(&mut self, type_id: std::any::TypeId) -> Option<Box<dyn Component>> {
        let removed_idx = self.components.iter().position(|c| c.matches_type(type_id));

        if let Some(idx) = removed_idx {
            Some(self.components.remove(idx))
        } else {
            None
        }
    }

    ///Removes the first `n` `Component`s. If there are not `n` `Component`s matching the type, it will return as many as do exist.
    fn remove_first_n_of(
        &mut self,
        type_id: std::any::TypeId,
        n: usize,
    ) -> Vec<Box<dyn Component>> {
        let mut count: usize = 0;
        self.components
            .extract_if(.., |c| {
                if count < n && c.matches_type(type_id) {
                    count += 1;
                    true
                } else {
                    false
                }
            })
            .collect()
    }

    fn print(&self) {
        println!("{:?}", self);
    }

    fn add_component(&mut self, component: Box<dyn Component>) {
        self.components.push(component);
    }
}

=======

use crate::components::PrintComponent;

initialize_components!();

>>>>>>> ee959f8045de4228aea573ee1eca56121822cc48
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
