#![allow(unused_variables)]
use crate::game_object::GameObject;

pub trait Component: std::fmt::Debug + engine_helpers::TypeComp {
    fn start(&mut self) {}
    fn update(&mut self, game_object: &mut GameObject) {}
    fn destroy(&mut self) {}
}
