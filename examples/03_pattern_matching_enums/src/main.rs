//! Lesson 3: Enums, Pattern Matching & Expression Evaluation
//! Aligned with Comprehensive Rust – Day 2 Morning.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Operation {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Expression {
    Op {
        op: Operation,
        left: Box<Expression>,
        right: Box<Expression>,
    },
    Value(i64),
}

fn eval(expr: &Expression) -> Result<i64, String> {
    match expr {
        Expression::Value(v) => Ok(*v),
        Expression::Op { op, left, right } => {
            let lhs = eval(left)?;
            let rhs = eval(right)?;
            match op {
                Operation::Add => Ok(lhs + rhs),
                Operation::Sub => Ok(lhs - rhs),
                Operation::Mul => Ok(lhs * rhs),
                Operation::Div => {
                    if rhs == 0 {
                        Err(String::from("division by zero"))
                    } else {
                        Ok(lhs / rhs)
                    }
                }
            }
        }
    }
}

fn val(n: i64) -> Box<Expression> {
    Box::new(Expression::Value(n))
}

fn op(op: Operation, left: Box<Expression>, right: Box<Expression>) -> Box<Expression> {
    Box::new(Expression::Op { op, left, right })
}

fn main() {
    // Evaluates: (19 + 23) * (10 - 8) / 2 = 42
    let expr = op(
        Operation::Div,
        op(
            Operation::Mul,
            op(Operation::Add, val(19), val(23)),
            op(Operation::Sub, val(10), val(8)),
        ),
        val(2),
    );
    println!("Expression result: {:?}", eval(&expr));

    let div_zero = op(Operation::Div, val(10), val(0));
    println!("Division by zero handled cleanly: {:?}", eval(&div_zero));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_eval_arithmetic() {
        let expr = op(Operation::Add, op(Operation::Mul, val(6), val(7)), val(8));
        assert_eq!(eval(&expr), Ok(50));
    }

    #[test]
    fn test_eval_division_by_zero() {
        let expr = op(Operation::Div, val(100), val(0));
        assert_eq!(eval(&expr), Err(String::from("division by zero")));
    }
}
