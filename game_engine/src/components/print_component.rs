use crate::landeria_engine::*;

#[component]
#[derive(Debug)]
pub struct PrintComponent {
    pub text: String,
}

impl Component for PrintComponent {
    fn start(&mut self) {
        println!("{}", self.text);
    }
}
