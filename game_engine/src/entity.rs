use engine_helpers::entity;
use crate::ENTITY_ID_ALLOCATOR;

//#[entity]
#[derive(Clone, PartialEq, Copy, Debug)]
pub struct Entity {
    pub id: u32,
    pub generation: u32
}