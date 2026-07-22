mod operation;

use std::io::{self, Write};
use operation::{MathOperation, MathError};

fn parse_expression(expression: &str) -> Result<MathOperation, MathError> {
    let mut parts = expression.split_whitespace();

    let left_str = parts.next().ok_or(MathError::IncompleteExpression)?;
    let left_val: f64 = left_str.parse().map_err(|_| MathError::InvalidNumber)?;

    let operator = parts.next().ok_or(MathError::IncompleteExpression)?;

    let right_str = parts.next().ok_or(MathError::IncompleteExpression)?;
    let right_val: f64 = right_str.parse().map_err(|_| MathError::InvalidNumber)?;

    match operator {
        "+" => Ok(MathOperation::Add(left_val, right_val)),
        "-" => Ok(MathOperation::Subtract(left_val, right_val)),
        "*" => Ok(MathOperation::Multiply(left_val, right_val)),
        "/" => Ok(MathOperation::Divide(left_val, right_val)),
        _ => Err(MathError::InvalidOperator),
    }
}

fn main() {
    

    loop {
        print!(">>>");
        io::stdout().flush().unwrap();

        let mut input = String::new();

        io::stdin().read_line(&mut input).expect("Error reading input from terminal");

        match input.trim() {
            "exit" => {
                println!("Goodbye!");
                break;
            }
            _ => {
                match parse_expression(input.trim()) {
                    Ok(operation) => {
                        match operation.execute() {
                            Ok(result) => {
                                println!("Result: {}", result);
                            }
                            Err(math_error) => {
                                println!("Math Error: {:?}", math_error);
                            }
                        }
                    }
                    Err(parse_error) => {
                        println!("Parsing Error: {:?}", parse_error);
                    }
                }
            }
        }
    }
}
