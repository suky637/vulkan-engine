use crate::{component, landeria_engine::Component, arithmetize};
#[arithmetize(exclude = (Add, Sub))]
#[component]
pub struct HealthComponent {
    #[arithmetic]
    current: u8,
    max: u32,
}

#[arithmetize(ty = "&str", exclude = (Mul, MulAssign, Div, DivAssign, Sub, SubAssign, AddAssign))]
struct Test {
    #[arithmetic]
    a: String
}

impl HealthComponent {
    /*
    pub fn reduce(&mut self, by: u32) {
        self.current = self.current.saturating_sub(by);
    }
    
    pub fn incremenent(&mut self, by: u32) {
        self.current = self.current.saturating_add(by);
    }
    
    pub fn set(&mut self, health: u32) {
        self.current = health;
    }
     */
}

/*
impl std::ops::Add<u32> for HealthComponent {
    type Output = HealthComponent;
    fn add(self, rhs: u32) -> Self::Output {
        HealthComponent::create(self.current + rhs, self.max)
    }
}

impl std::ops::Add<HealthComponent> for u32 {
    type Output = HealthComponent;
    fn add(self, rhs: HealthComponent) -> Self::Output {
        rhs.add(self)
    }
}

impl std::ops::Sub<u32> for HealthComponent {
    type Output = HealthComponent;
    fn sub(mut self, rhs: u32) -> Self::Output {
        self.reduce(rhs);
        self
    }
}

impl std::ops::Sub<HealthComponent> for u32 {
    type Output = HealthComponent;
    fn sub(self, rhs: HealthComponent) -> Self::Output {
        rhs.sub(self)
    }
}
 */