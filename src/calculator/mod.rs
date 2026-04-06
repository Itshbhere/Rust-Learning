pub enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
}

pub struct Calculator {
    operation: Operation,
    a: f64,
    b: f64,
}

impl Calculator {
    pub fn new(operation: Operation, a: f64, b: f64) -> Calculator {
        Calculator { operation, a, b }
    }

    pub fn calculate(&self) -> f64 {
        match self.operation {
            Operation::Add => self.a + self.b,
            Operation::Subtract => self.a - self.b,
            Operation::Multiply => self.a * self.b,
            Operation::Divide => self.a / self.b,
        }
    }
}
