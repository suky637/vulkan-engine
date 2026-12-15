use crate::{Entity};

pub struct SparseSet<T> {
    sparse: Vec<usize>,
    dense: Vec<Entity>,
    components: Vec<T>
}

#[allow(dead_code)]
impl<T> SparseSet<T> {
    pub const EMPTY: usize = usize::MAX;
    
    pub fn new() -> Self {
        Self {
            sparse: Vec::new(),
            dense: Vec::new(),
            components: Vec::new()
        }
    }
    
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            sparse: Vec::with_capacity(capacity),
            dense: Vec::with_capacity(capacity),
            components: Vec::with_capacity(capacity)
        }
    }
    
    pub fn contains(&self, entity: Entity) -> bool {
        let id = entity.id as usize;
        
        let Some(&index) = self.sparse.get(id) else {
            return false;
        };
        
        index != Self::EMPTY && self.dense.get(index) == Some(&entity)
    }
    
    pub fn insert(&mut self, entity: Entity, component: T) {
        let id = entity.id as usize;
        
        if id >= self.sparse.len() {
            self.sparse.resize(id + 1, Self::EMPTY);
        }
        
        // If exists, simply replace
        if self.contains(entity) {
            let index = self.sparse[id];
            self.components[index] = component;
            return;
        }
        
        let index = self.dense.len();
        self.dense.push(entity);
        self.components.push(component);
        
        self.sparse[id] = index;
    }
    
    /// Removes an `Entity` from the `SparseSet` using `swap_remove`
    pub fn remove(&mut self, entity: Entity) -> Option<T> {
        if !self.contains(entity) {
            return None;
        }
        
        let id = entity.id as usize;
        let index = self.sparse[id];
        
        let removed = self.components.swap_remove(index);
        self.dense.swap_remove(index);
        
        if index < self.dense.len() {
            let moved_entity = self.dense[index];
            
            self.sparse[moved_entity.id as usize] = index;
        }
        
        self.sparse[id] = Self::EMPTY;
        
        Some(removed)
    }
    
    pub fn get(&self, entity: Entity) -> Option<&T> {
        if !self.contains(entity) {
            return None;
        }
        
        let index = self.sparse[entity.id as usize];
        self.components.get(index)
    }
    
    pub fn get_mut(&mut self, entity: Entity) -> Option<&mut T> {
        if !self.contains(entity) {
            return None;
        }
        
        let index = self.sparse[entity.id as usize];
        self.components.get_mut(index)
    }
    
    pub fn iter(&self) -> impl Iterator<Item = (Entity, &T)> {
        self.dense
            .iter()
            .copied()
            .zip(self.components.iter())
    }
    
    pub fn len(&self) -> usize {
        self.dense.len()
    }
    
    pub fn is_empty(&self) -> bool {
        self.dense.is_empty()
    }
}