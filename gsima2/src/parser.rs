use std::f64::consts::{E, PI, TAU};
use std::fmt;
use std::ops::{Add, Div, Mul, Neg, Sub};

/// Número dual multivariable en 3D: almacena el valor escalar `val = f(x, y, z)`
/// junto con sus tres derivadas parciales `grad = [∂f/∂x, ∂f/∂y, ∂f/∂z]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dual3 {
    pub val: f64,
    pub grad: [f64; 3],
}

impl Dual3 {
    /// Constante con gradiente nulo.
    pub fn constant(val: f64) -> Self {
        Self {
            val,
            grad: [0.0, 0.0, 0.0],
        }
    }

    /// Variable independiente según eje (`0 => x`, `1 => y`, `2 => z`).
    pub fn variable(axis: usize, val: f64) -> Self {
        let mut grad = [0.0, 0.0, 0.0];
        grad[axis] = 1.0;
        Self { val, grad }
    }

    /// Regla de la cadena para una función unaria `g(u)` con derivada `dg_du`.
    fn chain(self, val: f64, dg_du: f64) -> Self {
        Self {
            val,
            grad: [
                self.grad[0] * dg_du,
                self.grad[1] * dg_du,
                self.grad[2] * dg_du,
            ],
        }
    }

    pub fn sin(self) -> Self {
        self.chain(self.val.sin(), self.val.cos())
    }

    pub fn cos(self) -> Self {
        self.chain(self.val.cos(), -self.val.sin())
    }

    pub fn tan(self) -> Self {
        let c = self.val.cos();
        self.chain(self.val.tan(), 1.0 / (c * c))
    }

    pub fn sqrt(self) -> Self {
        let s = self.val.sqrt();
        self.chain(s, 0.5 / s)
    }

    pub fn abs(self) -> Self {
        let d = if self.val > 0.0 {
            1.0
        } else if self.val < 0.0 {
            -1.0
        } else {
            0.0
        };
        self.chain(self.val.abs(), d)
    }

    pub fn exp(self) -> Self {
        let e = self.val.exp();
        self.chain(e, e)
    }

    pub fn ln(self) -> Self {
        self.chain(self.val.ln(), 1.0 / self.val)
    }

    pub fn log10(self) -> Self {
        self.chain(self.val.log10(), 1.0 / (self.val * 10.0_f64.ln()))
    }

    pub fn sinh(self) -> Self {
        self.chain(self.val.sinh(), self.val.cosh())
    }

    pub fn cosh(self) -> Self {
        self.chain(self.val.cosh(), self.val.sinh())
    }

    pub fn tanh(self) -> Self {
        let c = self.val.cosh();
        self.chain(self.val.tanh(), 1.0 / (c * c))
    }

    pub fn asin(self) -> Self {
        self.chain(self.val.asin(), 1.0 / (1.0 - self.val * self.val).sqrt())
    }

    pub fn acos(self) -> Self {
        self.chain(self.val.acos(), -1.0 / (1.0 - self.val * self.val).sqrt())
    }

    pub fn atan(self) -> Self {
        self.chain(self.val.atan(), 1.0 / (1.0 + self.val * self.val))
    }

    /// Potencia `self ^ exp`, evitando `ln` sobre bases negativas o nulas
    /// cuando el exponente es constante.
    pub fn pow(self, exp: Self) -> Self {
        if exp.grad == [0.0, 0.0, 0.0] {
            let p = exp.val;
            if p == 0.0 {
                return Self::constant(1.0);
            }
            if (p - p.round()).abs() < 1e-12 && p.abs() <= i32::MAX as f64 {
                let n = p.round() as i32;
                let val = self.val.powi(n);
                let dg_du = p * self.val.powi(n - 1);
                return self.chain(val, dg_du);
            }
            let val = self.val.powf(p);
            let dg_du = p * self.val.powf(p - 1.0);
            return self.chain(val, dg_du);
        }

        let val = self.val.powf(exp.val);
        let du = exp.val * self.val.powf(exp.val - 1.0);
        let dv = val * self.val.ln();
        Self {
            val,
            grad: [
                self.grad[0] * du + exp.grad[0] * dv,
                self.grad[1] * du + exp.grad[1] * dv,
                self.grad[2] * du + exp.grad[2] * dv,
            ],
        }
    }

    pub fn min(self, other: Self) -> Self {
        if self.val <= other.val {
            self
        } else {
            other
        }
    }

    pub fn max(self, other: Self) -> Self {
        if self.val >= other.val {
            self
        } else {
            other
        }
    }
}

impl Neg for Dual3 {
    type Output = Self;

    fn neg(self) -> Self {
        Self {
            val: -self.val,
            grad: [-self.grad[0], -self.grad[1], -self.grad[2]],
        }
    }
}

impl Add for Dual3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            val: self.val + rhs.val,
            grad: [
                self.grad[0] + rhs.grad[0],
                self.grad[1] + rhs.grad[1],
                self.grad[2] + rhs.grad[2],
            ],
        }
    }
}

impl Sub for Dual3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self {
            val: self.val - rhs.val,
            grad: [
                self.grad[0] - rhs.grad[0],
                self.grad[1] - rhs.grad[1],
                self.grad[2] - rhs.grad[2],
            ],
        }
    }
}

impl Mul for Dual3 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        Self {
            val: self.val * rhs.val,
            grad: [
                self.grad[0] * rhs.val + self.val * rhs.grad[0],
                self.grad[1] * rhs.val + self.val * rhs.grad[1],
                self.grad[2] * rhs.val + self.val * rhs.grad[2],
            ],
        }
    }
}

impl Div for Dual3 {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        let denom = rhs.val * rhs.val;
        Self {
            val: self.val / rhs.val,
            grad: [
                (self.grad[0] * rhs.val - self.val * rhs.grad[0]) / denom,
                (self.grad[1] * rhs.val - self.val * rhs.grad[1]) / denom,
                (self.grad[2] * rhs.val - self.val * rhs.grad[2]) / denom,
            ],
        }
    }
}

/// Error de análisis léxico o sintáctico con posición aproximada en bytes/caracteres.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub pos: usize,
    pub message: String,
}

impl ParseError {
    fn new(pos: usize, message: impl Into<String>) -> Self {
        Self {
            pos,
            message: message.into(),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Error en posición {}: {}", self.pos, self.message)
    }
}

impl std::error::Error for ParseError {}

#[derive(Clone, Debug, PartialEq)]
enum TokenKind {
    Number(f64),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    LParen,
    RParen,
    Comma,
    Equal,
}

#[derive(Clone, Debug)]
struct Token {
    kind: TokenKind,
    pos: usize,
}

fn tokenize(input: &str) -> Result<Vec<Token>, ParseError> {
    let bytes = input.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;

    while i < bytes.len() {
        let ch = bytes[i] as char;
        if ch.is_ascii_whitespace() {
            i += 1;
            continue;
        }

        let start = i;
        if ch.is_ascii_digit() || (ch == '.' && i + 1 < bytes.len() && (bytes[i + 1] as char).is_ascii_digit()) {
            while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                i += 1;
            }
            if i < bytes.len() && bytes[i] == b'.' {
                i += 1;
                while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                    i += 1;
                }
            }
            // Notación científica opcional (ej. 1e-3, 2.5E4)
            if i < bytes.len() && (bytes[i] == b'e' || bytes[i] == b'E') {
                let mut exp_end = i + 1;
                if exp_end < bytes.len() && (bytes[exp_end] == b'+' || bytes[exp_end] == b'-') {
                    exp_end += 1;
                }
                if exp_end < bytes.len() && (bytes[exp_end] as char).is_ascii_digit() {
                    i = exp_end;
                    while i < bytes.len() && (bytes[i] as char).is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            let num_str = &input[start..i];
            let value = num_str
                .parse::<f64>()
                .map_err(|_| ParseError::new(start, format!("Número inválido: '{num_str}'")))?;
            tokens.push(Token {
                kind: TokenKind::Number(value),
                pos: start,
            });
            continue;
        }

        if ch.is_ascii_alphabetic() || ch == '_' {
            while i < bytes.len() && ((bytes[i] as char).is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Ident(input[start..i].to_ascii_lowercase()),
                pos: start,
            });
            continue;
        }

        let kind = match ch {
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '^' => TokenKind::Caret,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            ',' => TokenKind::Comma,
            '=' => TokenKind::Equal,
            _ => {
                return Err(ParseError::new(
                    start,
                    format!("Carácter no reconocido: '{ch}'"),
                ));
            }
        };
        tokens.push(Token { kind, pos: start });
        i += 1;
    }

    Ok(tokens)
}

#[derive(Clone, Copy, Debug)]
enum UnaryFn {
    Sin,
    Cos,
    Tan,
    Sqrt,
    Abs,
    Exp,
    Ln,
    Log10,
    Sinh,
    Cosh,
    Tanh,
    Asin,
    Acos,
    Atan,
}

#[derive(Clone, Copy, Debug)]
enum BinaryFn {
    Pow,
    Min,
    Max,
}

#[derive(Clone, Debug)]
enum Node {
    Const(f64),
    Var(usize),
    Neg(Box<Node>),
    Add(Box<Node>, Box<Node>),
    Sub(Box<Node>, Box<Node>),
    Mul(Box<Node>, Box<Node>),
    Div(Box<Node>, Box<Node>),
    Pow(Box<Node>, Box<Node>),
    UnaryCall(UnaryFn, Box<Node>),
    BinaryCall(BinaryFn, Box<Node>, Box<Node>),
}

impl Node {
    fn eval_dual(&self, x: f64, y: f64, z: f64) -> Dual3 {
        match self {
            Self::Const(v) => Dual3::constant(*v),
            Self::Var(0) => Dual3::variable(0, x),
            Self::Var(1) => Dual3::variable(1, y),
            Self::Var(_) => Dual3::variable(2, z),
            Self::Neg(a) => -a.eval_dual(x, y, z),
            Self::Add(a, b) => a.eval_dual(x, y, z) + b.eval_dual(x, y, z),
            Self::Sub(a, b) => a.eval_dual(x, y, z) - b.eval_dual(x, y, z),
            Self::Mul(a, b) => a.eval_dual(x, y, z) * b.eval_dual(x, y, z),
            Self::Div(a, b) => a.eval_dual(x, y, z) / b.eval_dual(x, y, z),
            Self::Pow(a, b) => a.eval_dual(x, y, z).pow(b.eval_dual(x, y, z)),
            Self::UnaryCall(func, a) => {
                let u = a.eval_dual(x, y, z);
                match func {
                    UnaryFn::Sin => u.sin(),
                    UnaryFn::Cos => u.cos(),
                    UnaryFn::Tan => u.tan(),
                    UnaryFn::Sqrt => u.sqrt(),
                    UnaryFn::Abs => u.abs(),
                    UnaryFn::Exp => u.exp(),
                    UnaryFn::Ln => u.ln(),
                    UnaryFn::Log10 => u.log10(),
                    UnaryFn::Sinh => u.sinh(),
                    UnaryFn::Cosh => u.cosh(),
                    UnaryFn::Tanh => u.tanh(),
                    UnaryFn::Asin => u.asin(),
                    UnaryFn::Acos => u.acos(),
                    UnaryFn::Atan => u.atan(),
                }
            }
            Self::BinaryCall(func, a, b) => {
                let u = a.eval_dual(x, y, z);
                let v = b.eval_dual(x, y, z);
                match func {
                    BinaryFn::Pow => u.pow(v),
                    BinaryFn::Min => u.min(v),
                    BinaryFn::Max => u.max(v),
                }
            }
        }
    }
}

/// Expresión matemática compilada `f(x, y, z)` lista para evaluarse con números duales.
#[derive(Clone, Debug)]
pub struct Expr {
    root: Node,
}

impl Expr {
    /// Parsea una expresión en `x, y, z` (acepta también ecuaciones `izq = der`,
    /// que se normalizan como `(izq) - (der)`).
    pub fn parse(input: &str) -> Result<Self, ParseError> {
        let tokens = tokenize(input)?;
        if tokens.is_empty() {
            return Err(ParseError::new(0, "La expresión está vacía"));
        }

        let mut parser = Parser {
            tokens: &tokens,
            cursor: 0,
            end_pos: input.len(),
        };
        let mut root = parser.parse_add_sub()?;

        if let Some(tok) = parser.peek() {
            if tok.kind == TokenKind::Equal {
                parser.cursor += 1;
                let rhs = parser.parse_add_sub()?;
                root = Node::Sub(Box::new(root), Box::new(rhs));
            }
        }

        if let Some(tok) = parser.peek() {
            return Err(ParseError::new(
                tok.pos,
                format!("Token inesperado: '{}'", describe_token(&tok.kind)),
            ));
        }

        Ok(Self { root })
    }

    /// Evalúa `f(x, y, z)` y su gradiente `∇f = [∂f/∂x, ∂f/∂y, ∂f/∂z]`.
    pub fn eval(&self, x: f64, y: f64, z: f64) -> (f64, [f64; 3]) {
        let d = self.eval_dual(x, y, z);
        (d.val, d.grad)
    }

    /// Evalúa `f(x, y, z)` devolviendo el número dual completo `Dual3`.
    pub fn eval_dual(&self, x: f64, y: f64, z: f64) -> Dual3 {
        self.root.eval_dual(x, y, z)
    }
}

struct Parser<'a> {
    tokens: &'a [Token],
    cursor: usize,
    end_pos: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.cursor)
    }

    fn current_pos(&self) -> usize {
        self.peek().map_or(self.end_pos, |t| t.pos)
    }

    fn starts_implicit_factor(kind: &TokenKind) -> bool {
        matches!(
            kind,
            TokenKind::Number(_) | TokenKind::Ident(_) | TokenKind::LParen
        )
    }

    fn parse_add_sub(&mut self) -> Result<Node, ParseError> {
        let mut node = self.parse_mul_div()?;
        while let Some(tok) = self.peek() {
            match tok.kind {
                TokenKind::Plus => {
                    self.cursor += 1;
                    let rhs = self.parse_mul_div()?;
                    node = Node::Add(Box::new(node), Box::new(rhs));
                }
                TokenKind::Minus => {
                    self.cursor += 1;
                    let rhs = self.parse_mul_div()?;
                    node = Node::Sub(Box::new(node), Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(node)
    }

    fn parse_mul_div(&mut self) -> Result<Node, ParseError> {
        let mut node = self.parse_unary()?;
        while let Some(tok) = self.peek() {
            match &tok.kind {
                TokenKind::Star => {
                    self.cursor += 1;
                    let rhs = self.parse_unary()?;
                    node = Node::Mul(Box::new(node), Box::new(rhs));
                }
                TokenKind::Slash => {
                    self.cursor += 1;
                    let rhs = self.parse_unary()?;
                    node = Node::Div(Box::new(node), Box::new(rhs));
                }
                kind if Self::starts_implicit_factor(kind) => {
                    let rhs = self.parse_unary()?;
                    node = Node::Mul(Box::new(node), Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(node)
    }

    fn parse_unary(&mut self) -> Result<Node, ParseError> {
        if let Some(tok) = self.peek() {
            match tok.kind {
                TokenKind::Plus => {
                    self.cursor += 1;
                    return self.parse_unary();
                }
                TokenKind::Minus => {
                    self.cursor += 1;
                    let inner = self.parse_unary()?;
                    return Ok(Node::Neg(Box::new(inner)));
                }
                _ => {}
            }
        }
        self.parse_power()
    }

    fn parse_power(&mut self) -> Result<Node, ParseError> {
        let base = self.parse_primary()?;
        if let Some(tok) = self.peek() {
            if tok.kind == TokenKind::Caret {
                self.cursor += 1;
                let exp = self.parse_unary()?;
                return Ok(Node::Pow(Box::new(base), Box::new(exp)));
            }
        }
        Ok(base)
    }

    fn parse_primary(&mut self) -> Result<Node, ParseError> {
        let tok = self
            .peek()
            .cloned()
            .ok_or_else(|| ParseError::new(self.end_pos, "Se esperaba un operando"))?;

        match tok.kind {
            TokenKind::Number(v) => {
                self.cursor += 1;
                Ok(Node::Const(v))
            }
            TokenKind::LParen => {
                self.cursor += 1;
                let inner = self.parse_add_sub()?;
                match self.peek() {
                    Some(t) if t.kind == TokenKind::RParen => {
                        self.cursor += 1;
                        Ok(inner)
                    }
                    _ => Err(ParseError::new(
                        self.current_pos(),
                        "Falta paréntesis de cierre ')'",
                    )),
                }
            }
            TokenKind::Ident(name) => {
                self.cursor += 1;
                if let Some(func) = unary_fn_from_name(&name) {
                    let arg = self.parse_call_single_arg(&name)?;
                    return Ok(Node::UnaryCall(func, Box::new(arg)));
                }
                if let Some(func) = binary_fn_from_name(&name) {
                    let (a, b) = self.parse_call_two_args(&name)?;
                    return Ok(Node::BinaryCall(func, Box::new(a), Box::new(b)));
                }
                match name.as_str() {
                    "x" => Ok(Node::Var(0)),
                    "y" => Ok(Node::Var(1)),
                    "z" => Ok(Node::Var(2)),
                    "pi" => Ok(Node::Const(PI)),
                    "tau" => Ok(Node::Const(TAU)),
                    "e" => Ok(Node::Const(E)),
                    _ => Err(ParseError::new(
                        tok.pos,
                        format!("Identificador desconocido: '{name}'"),
                    )),
                }
            }
            other => Err(ParseError::new(
                tok.pos,
                format!("Se esperaba un número, variable o '(', no '{}'", describe_token(&other)),
            )),
        }
    }

    fn parse_call_single_arg(&mut self, fn_name: &str) -> Result<Node, ParseError> {
        self.expect_lparen(fn_name)?;
        let arg = self.parse_add_sub()?;
        self.expect_rparen(fn_name)?;
        Ok(arg)
    }

    fn parse_call_two_args(&mut self, fn_name: &str) -> Result<(Node, Node), ParseError> {
        self.expect_lparen(fn_name)?;
        let first = self.parse_add_sub()?;
        match self.peek() {
            Some(t) if t.kind == TokenKind::Comma => self.cursor += 1,
            _ => {
                return Err(ParseError::new(
                    self.current_pos(),
                    format!("La función '{fn_name}' requiere dos argumentos separados por ','"),
                ));
            }
        }
        let second = self.parse_add_sub()?;
        self.expect_rparen(fn_name)?;
        Ok((first, second))
    }

    fn expect_lparen(&mut self, fn_name: &str) -> Result<(), ParseError> {
        match self.peek() {
            Some(t) if t.kind == TokenKind::LParen => {
                self.cursor += 1;
                Ok(())
            }
            _ => Err(ParseError::new(
                self.current_pos(),
                format!("Se esperaba '(' después de '{fn_name}'"),
            )),
        }
    }

    fn expect_rparen(&mut self, fn_name: &str) -> Result<(), ParseError> {
        match self.peek() {
            Some(t) if t.kind == TokenKind::RParen => {
                self.cursor += 1;
                Ok(())
            }
            _ => Err(ParseError::new(
                self.current_pos(),
                format!("Falta ')' al cerrar '{fn_name}(...)'"),
            )),
        }
    }
}

fn unary_fn_from_name(name: &str) -> Option<UnaryFn> {
    match name {
        "sin" | "sen" => Some(UnaryFn::Sin),
        "cos" => Some(UnaryFn::Cos),
        "tan" => Some(UnaryFn::Tan),
        "sqrt" => Some(UnaryFn::Sqrt),
        "abs" => Some(UnaryFn::Abs),
        "exp" => Some(UnaryFn::Exp),
        "ln" => Some(UnaryFn::Ln),
        "log" | "log10" => Some(UnaryFn::Log10),
        "sinh" => Some(UnaryFn::Sinh),
        "cosh" => Some(UnaryFn::Cosh),
        "tanh" => Some(UnaryFn::Tanh),
        "asin" => Some(UnaryFn::Asin),
        "acos" => Some(UnaryFn::Acos),
        "atan" => Some(UnaryFn::Atan),
        _ => None,
    }
}

fn binary_fn_from_name(name: &str) -> Option<BinaryFn> {
    match name {
        "pow" => Some(BinaryFn::Pow),
        "min" => Some(BinaryFn::Min),
        "max" => Some(BinaryFn::Max),
        _ => None,
    }
}

fn describe_token(kind: &TokenKind) -> String {
    match kind {
        TokenKind::Number(v) => v.to_string(),
        TokenKind::Ident(s) => s.clone(),
        TokenKind::Plus => "+".to_owned(),
        TokenKind::Minus => "-".to_owned(),
        TokenKind::Star => "*".to_owned(),
        TokenKind::Slash => "/".to_owned(),
        TokenKind::Caret => "^".to_owned(),
        TokenKind::LParen => "(".to_owned(),
        TokenKind::RParen => ")".to_owned(),
        TokenKind::Comma => ",".to_owned(),
        TokenKind::Equal => "=".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(a: f64, b: f64, tol: f64) {
        assert!(
            (a - b).abs() <= tol,
            "esperado {b}, obtenido {a} (diferencia {})",
            (a - b).abs()
        );
    }

    #[test]
    fn evaluates_sphere_scalar_and_exact_gradient() {
        let expr = Expr::parse("x^2 + y^2 + z^2 - 1").unwrap();

        // En (1, 0, 0): f = 0, grad = [2, 0, 0]
        let (val, grad) = expr.eval(1.0, 0.0, 0.0);
        assert_close(val, 0.0, 1e-12);
        assert_close(grad[0], 2.0, 1e-12);
        assert_close(grad[1], 0.0, 1e-12);
        assert_close(grad[2], 0.0, 1e-12);

        // En (-2, 3, -1): f = 4 + 9 + 1 - 1 = 13, grad = [-4, 6, -2]
        let (val, grad) = expr.eval(-2.0, 3.0, -1.0);
        assert_close(val, 13.0, 1e-12);
        assert_close(grad[0], -4.0, 1e-12);
        assert_close(grad[1], 6.0, 1e-12);
        assert_close(grad[2], -2.0, 1e-12);
    }

    #[test]
    fn handles_implicit_multiplication_and_precedence() {
        // -x^2 debe ser -(x^2), y 2x^2 + 3xy - (y+1)(z-1) debe respetarse
        let expr = Expr::parse("-x^2 + 2x y - 3(z + 1)").unwrap();
        let (val, grad) = expr.eval(2.0, 5.0, -1.0);
        // f(2, 5, -1) = -4 + 2*2*5 - 3*0 = 16
        // ∂f/∂x = -2x + 2y = -4 + 10 = 6
        // ∂f/∂y = 2x = 4
        // ∂f/∂z = -3
        assert_close(val, 16.0, 1e-12);
        assert_close(grad[0], 6.0, 1e-12);
        assert_close(grad[1], 4.0, 1e-12);
        assert_close(grad[2], -3.0, 1e-12);
    }

    #[test]
    fn evaluates_right_associative_and_negative_exponents() {
        let expr = Expr::parse("x^-2 + 2^3").unwrap();
        let (val, grad) = expr.eval(2.0, 0.0, 0.0);
        // 2^-2 + 8 = 8.25, ∂/∂x = -2 * 2^-3 = -0.25
        assert_close(val, 8.25, 1e-12);
        assert_close(grad[0], -0.25, 1e-12);

        let tower = Expr::parse("2^1^3").unwrap();
        assert_close(tower.eval(0.0, 0.0, 0.0).0, 2.0, 1e-12);
    }

    #[test]
    fn evaluates_transcendental_functions_and_constants() {
        // Gyroid aproximado: sin(x)*cos(y) + sin(y)*cos(z) + sin(z)*cos(x)
        let gyroid = Expr::parse("sin(x)*cos(y) + sin(y)*cos(z) + sin(z)*cos(x)").unwrap();
        let (x, y, z) = (0.3, -0.7, 1.1);
        let (val, grad) = gyroid.eval(x, y, z);

        let expected_val = x.sin() * y.cos() + y.sin() * z.cos() + z.sin() * x.cos();
        let expected_dx = x.cos() * y.cos() - z.sin() * x.sin();
        let expected_dy = -x.sin() * y.sin() + y.cos() * z.cos();
        let expected_dz = -y.sin() * z.sin() + z.cos() * x.cos();

        assert_close(val, expected_val, 1e-12);
        assert_close(grad[0], expected_dx, 1e-12);
        assert_close(grad[1], expected_dy, 1e-12);
        assert_close(grad[2], expected_dz, 1e-12);

        let pi_expr = Expr::parse("cos(pi * x)").unwrap();
        let (v, g) = pi_expr.eval(1.0, 0.0, 0.0);
        assert_close(v, -1.0, 1e-12);
        assert_close(g[0], 0.0, 1e-12);
    }

    #[test]
    fn evaluates_division_sqrt_exp_ln_and_csg_min_max() {
        let expr = Expr::parse("sqrt(x^2 + y^2) + exp(z) / (1 + ln(x))").unwrap();
        let (x, y, z) = (2.0_f64, 3.0_f64, 0.5_f64);
        let (val, grad) = expr.eval(x, y, z);

        // Comparación con diferencias finitas centrales de paso h = 1e-7
        let h = 1e-7;
        let f = |px: f64, py: f64, pz: f64| expr.eval(px, py, pz).0;
        assert!(val.is_finite());
        assert_close(grad[0], (f(x + h, y, z) - f(x - h, y, z)) / (2.0 * h), 1e-6);
        assert_close(grad[1], (f(x, y + h, z) - f(x, y - h, z)) / (2.0 * h), 1e-6);
        assert_close(grad[2], (f(x, y, z + h) - f(x, y, z - h)) / (2.0 * h), 1e-6);

        let csg = Expr::parse("max(x^2 + y^2 + z^2 - 1, -x)").unwrap();
        // En (0.5, 0, 0): esfera = -0.75, -x = -0.5 -> gana -x con grad [-1, 0, 0]
        let (v, g) = csg.eval(0.5, 0.0, 0.0);
        assert_close(v, -0.5, 1e-12);
        assert_close(g[0], -1.0, 1e-12);
    }

    #[test]
    fn normalizes_equation_with_equals_sign() {
        let expr = Expr::parse("x^2 + y^2 + z^2 = 4").unwrap();
        let (val, grad) = expr.eval(2.0, 0.0, 0.0);
        assert_close(val, 0.0, 1e-12);
        assert_close(grad[0], 4.0, 1e-12);
    }

    #[test]
    fn reports_meaningful_syntax_errors() {
        assert!(Expr::parse("").is_err());
        assert!(Expr::parse("   ").is_err());
        assert!(Expr::parse("x^2 + ").is_err());
        assert!(Expr::parse("sin(x").is_err());
        assert!(Expr::parse("w + 1").is_err());
        assert!(Expr::parse("x = y = z").is_err());
        assert!(Expr::parse("min(x)").is_err());
        assert!(Expr::parse("x^2 + @").is_err());
    }
}
