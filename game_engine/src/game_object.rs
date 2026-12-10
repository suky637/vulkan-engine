use crate::component;

#[derive(Default, Debug)]
pub struct GameObject {
    pub components: Vec<Box<dyn component::Component>>,
}

impl GameObject {
    ///Calls `start` for every `Component`.
    pub fn start(&mut self) {
        self.components.iter_mut().for_each(|c| c.start());
    }

    #[inline]
    pub fn update(&mut self) {
        self.components.iter_mut().for_each(|c| c.update());
    }

    ///Removes the first component of `type_id`, returning `None` if none is found.
    pub fn remove_first_of(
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
    pub fn remove_last_of(
        &mut self,
        type_id: std::any::TypeId,
    ) -> Option<Box<dyn component::Component>> {
        let removed_idx = self.components.iter().rev().position(|c| c.matches_type(type_id));

        if let Some(idx) = removed_idx {
            Some(self.components.remove(idx))
        } else {
            None
        }
    }

    ///Removes the first `n` `Component`s. If there are not `n` `Component`s matching the type, it will return as many as do exist.
    pub fn remove_first_n_of(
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
    pub fn remove_last_n_of(
        &mut self,
        type_id: std::any::TypeId,
        n: usize,
    ) -> Vec<Box<dyn component::Component>> {
        let mut count: usize = 0;
        self.reverse_components();
        
        let last_n = self.components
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

<<<<<<< HEAD
    /// Adds a component and calls `start` on it.
    #[inline]
    pub fn init_component(&mut self, mut component: Box<dyn component::Component>) {
        component.start();
        self.add_component(component);
=======
    pub fn add_component(mut self, mut component: Box<dyn component::Component>) -> GameObject {
        component.start();
        self.components.push(component);
        self
>>>>>>> f03a5521f827216a559e3fe8bc2d1593217347df
    }
    
    /// Adds a component without initializing it.
    #[inline]
    pub fn add_component(&mut self, mut component: Box<dyn component::Component>) {
        self.components.push(component);
    }
}