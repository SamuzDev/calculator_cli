#[derive(Debug)]
pub enum MathOperation {
    Add(f64, f64),
    Subtract(f64, f64),
    Multiply(f64, f64),
    Divide(f64, f64)
}

#[derive(Debug)]
pub enum MathError {
    DivisionByZero,
    InvalidOperator,
    InvalidNumber,
    IncompleteExpression
}

impl MathOperation {
    pub fn execute(&self) -> Result<f64, MathError> {
        match self {
            MathOperation::Add(a, b) => Ok(a + b),
            MathOperation::Subtract(a, b) => Ok(a - b),
            MathOperation::Multiply(a, b) => Ok(a * b),
            MathOperation::Divide(a, b) => {
                if *b == 0.0 {
                    Err(MathError::DivisionByZero)
                } else {
                    Ok(a / b)
                }
            },
        }
    }
}