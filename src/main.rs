mod calculator;
fn main() {
    println!("-------Calculator module---------");
    let calc = calculator::Calculator::new(calculator::Operation::Add, 1.0, 2.0);
    println!("Result of Add: {}", calc.calculate());
    let calc = calculator::Calculator::new(calculator::Operation::Subtract, 1.0, 2.0);
    println!("Result of Subtract: {}", calc.calculate());
    let calc = calculator::Calculator::new(calculator::Operation::Multiply, 1.0, 2.0);
    println!("Result of Multiply: {}", calc.calculate());
    let calc = calculator::Calculator::new(calculator::Operation::Divide, 1.0, 2.0);
    println!("Result of Divide: {}", calc.calculate());
}
