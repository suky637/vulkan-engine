#![allow(dead_code)]

use crate::component;
use crate::transform::Transform;

#[derive(Debug)]
pub struct GameObject {
    pub transform: Transform,
    pub components: Vec<Box<dyn component::Component>>,
}

impl GameObject {
    pub fn new() -> GameObject {
        GameObject {
            transform: Transform::zero(),
            components: vec![],
        }
    }

    ///Calls `start` for every `Component`.
    pub fn start(&mut self) {
        self.components.iter_mut().for_each(|c| c.start());
    }

    #[inline]
    pub fn update(&mut self) {
        let mut components = std::mem::take(&mut self.components);
        components.iter_mut().for_each(|c| c.update(self));
        self.components = components;
    }

    ///Removes the first component of `type_id`, returning `None` if none is found.
    pub fn take_first_of(
        &mut self,
        type_id: std::any::TypeId,
    ) -> Option<Box<dyn component::Component>> {
        let removed_idx = self.components.iter().position(|c| c.matches_type(type_id));

        if let Some(idx) = removed_idx {
            Some(self.components.remove(idx))
        } else {
            None
        }
    }

    ///Removes the last component of `type_id`, returning `None` if none is found.
    pub fn take_last_of(
        &mut self,
        type_id: std::any::TypeId,
    ) -> Option<Box<dyn component::Component>> {
        let removed_idx = self
            .components
            .iter()
            .rev()
            .position(|c| c.matches_type(type_id));

        if let Some(idx) = removed_idx {
            Some(self.components.remove(idx))
        } else {
            None
        }
    }

    ///Removes the first `n` `Component`s. If there are not `n` `Component`s matching the type, it will return as many as do exist.
    pub fn take_first_n_of(
        &mut self,
        type_id: std::any::TypeId,
        n: usize,
    ) -> Vec<Box<dyn component::Component>> {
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

    ///Removes the last `n` `Component`s. If there are not `n` `Component`s matching the type, it will return as many as do exist.
    pub fn take_last_n_of(
        &mut self,
        type_id: std::any::TypeId,
        n: usize,
    ) -> Vec<Box<dyn component::Component>> {
        let mut count: usize = 0;
        self.reverse_components();

        let last_n = self
            .components
            .extract_if(.., |c| {
                if count < n && c.matches_type(type_id) {
                    count += 1;
                    true
                } else {
                    false
                }
            })
            .collect();
        self.reverse_components(); // reverse back to normal

        last_n
    }

    /// Reverses the order of all components.
    #[inline]
    pub fn reverse_components(&mut self) {
        self.components.reverse();
    }

    pub fn print(&self) {
        println!("{:?}", self);
    }

    /// Adds a component and calls `start` on it.
    #[inline]
    pub fn init_component(mut self, mut component: Box<dyn component::Component>) -> Self {
        component.start();
        self.add_component(component);
        self
    }

    /// Adds a component without initializing it.
    #[inline]
    pub fn add_component(&mut self, component: Box<dyn component::Component>) {
        self.components.push(component);
    }
}
