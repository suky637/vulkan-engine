pub trait TypeCheck {
    fn as_any(&self) -> &dyn std::any::Any;
    fn matches_type(&self, ty: std::any::TypeId) -> bool;
}

pub trait Component: std::fmt::Debug + TypeCheck {
    fn start(&mut self) {}
    fn update(&mut self) {}
}
