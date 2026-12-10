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

    pub fn print(&self) {
        println!("{:?}", self);
    }

    pub fn add_component(mut self, mut component: Box<dyn component::Component>) -> GameObject {
        component.start();
        self.components.push(component);
        self
    }
}
