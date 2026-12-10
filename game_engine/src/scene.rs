use crate::game_object::GameObject;

pub struct Scene {
    pub game_objects: Vec<GameObject>,
}

impl Scene {
    pub fn create(game_objects: Vec<GameObject>) -> Scene {
        Scene {
            game_objects: game_objects,
        }
    }

    pub fn update(&mut self) {
        self.game_objects.iter_mut().for_each(|g| g.update());
    }
}

impl std::ops::Drop for Scene {
    fn drop(&mut self) {
        self.game_objects
            .iter_mut()
            .for_each(|g| g.components.iter_mut().for_each(|c| c.destroy()));
    }
}
