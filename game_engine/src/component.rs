pub trait Component: std::fmt::Debug + engine_helpers::TypeComp {
    fn start(&mut self) {}
    fn update(&mut self) {}
    fn destroy(&mut self) {}
}
