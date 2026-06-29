use crate::lexing::Token;

pub enum Expression {
    Literal(Literal),
    Unary(Unary),
    Binary(Binary),
    Grouping(Grouping),
}

pub enum Literal {
    Number,
    String,
    True,
    False,
    Null,
}

pub struct Unary {
    op: Token,
    right: Box<Expression>,
}

pub struct Binary {
    left: Box<Expression>,
    right: Box<Expression>,
    op: Token,
}

pub struct Grouping {
    expr: Box<Expression>,
}

pub trait ExpressionVisitor<T> {
    fn visit_literal(&mut self, literal: &Literal) -> T;
    fn visit_unary(&mut self, unary: &Unary) -> T;
    fn visit_binary(&mut self, binary: &Binary) -> T;
    fn visit_grouping(&mut self, grouping: &Grouping) -> T;
}

impl Expression {
    pub fn accept<R>(&self, visitor: &mut impl ExpressionVisitor<R>) -> R {
        match self {
            Expression::Literal(l) => visitor.visit_literal(l),
            Expression::Unary(u) => visitor.visit_unary(u),
            Expression::Binary(b) => visitor.visit_binary(b),
            Expression::Grouping(g) => visitor.visit_grouping(g),
        }
    }
}

pub struct AstPrinter;

impl AstPrinter {
    fn expression_to_string(&mut self, expr: Expression) -> String {
        expr.accept(self)
    }
}

impl ExpressionVisitor<String> for AstPrinter {
    fn visit_literal(&mut self, literal: &Literal) -> String {
        match literal {
            Literal::Number => "number".to_string(),
            Literal::String => "string".to_string(),
            Literal::True => "true".to_string(),
            Literal::False => "false".to_string(),
            Literal::Null => "null".to_string(),
        }
    }
    fn visit_unary(&mut self, unary: &Unary) -> String {
        format!("({:?} {})", unary.op, unary.right.accept(self))
    }
    fn visit_binary(&mut self, binary: &Binary) -> String {
        format!(
            "({:?} {} {})",
            binary.op,
            binary.left.accept(self),
            binary.right.accept(self)
        )
    }
    fn visit_grouping(&mut self, grouping: &Grouping) -> String {
        format!("(Group {})", grouping.expr.accept(self))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quicktest() {
        let test: Expression = Expression::Binary(Binary {
            left: Box::new(Expression::Unary(Unary {
                op: Token::Minus,
                right: Box::new(Expression::Literal(Literal::Number)),
            })),
            right: Box::new(Expression::Grouping(Grouping {
                expr: Box::new(Expression::Literal(Literal::Number)),
            })),
            op: Token::Star,
        });

        let mut printer = AstPrinter;
        let test_string = printer.expression_to_string(test);
        println!("{}", test_string);
        assert_eq!(test_string, "(Star (Minus number) (Group number))");
    }
}
