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
    fn as_any(&self) -> &dyn std::any::Any;
    fn matches_type(&self, ty: std::any::TypeId) -> bool;
}
