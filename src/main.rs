mod calculator;
pub mod ed448;
mod guess;
mod todo;
fn main() {
    // println!("-------Calculator module---------");
    // let calc = calculator::Calculator::new(calculator::Operation::Add, 1.0, 2.0);
    // println!("Result of Add: {}", calc.calculate());
    // let calc = calculator::Calculator::new(calculator::Operation::Subtract, 1.0, 2.0);
    // println!("Result of Subtract: {}", calc.calculate());
    // let calc = calculator::Calculator::new(calculator::Operation::Multiply, 1.0, 2.0);
    // println!("Result of Multiply: {}", calc.calculate());
    // let calc = calculator::Calculator::new(calculator::Operation::Divide, 1.0, 2.0);
    // println!("Result of Divide: {}", calc.calculate());

    // println!("---------Guess Module-------------");
    // let _guess = guess::Guess::ask_guess();

    println!("---------Todo Module-------------");
    let mut todo = todo::Todo::create_task();
    println!("Task: {}", todo.get_title());
    println!("Status: {}", todo.get_status());
    println!("Task ID: {}", todo.get_task_id());
    println!("Task Created At: {:?}", todo.get_task_created_at());

    todo.change_status();
    println!("Status: {}", todo.get_status());
}
