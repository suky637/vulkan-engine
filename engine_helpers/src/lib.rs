#![allow(dead_code)]
pub use engine_macros::*;

fn add(left: u64, right: u64) -> u64 {
    left + right
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
}

pub trait TypeComp {
    /// Casts `Self` to `dyn Any`.
    fn as_any(&self) -> &dyn std::any::Any;

    /// Verifies is the `TypeId` of `Self` is equal to `ty`.
    fn matches_type(&self, ty: std::any::TypeId) -> bool {
        self.as_any().type_id() == ty
    }
}

pub trait Arithmetic {}
