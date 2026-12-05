// ast.rs — AST node definitions for LLML
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinOp {
    Add, Sub, Mul, Div, Mod,
    Eq, Neq, Lt, Gt, Le, Ge,
    And, Or, In,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnOp { Neg, Not }

#[derive(Debug, Clone)]
pub enum Expr {
    Num(f64),
    Str(String),
    Bool(bool),
    Nothing,
    List(Vec<Expr>),
    Map(Vec<(String, Expr)>),
    Var(String, usize),
    Call { callee: Box<Expr>, args: Vec<Expr>, line: usize },
    Index { obj: Box<Expr>, idx: Box<Expr>, line: usize },
    Field { obj: Box<Expr>, name: String, line: usize },
    Unary { op: UnOp, expr: Box<Expr>, line: usize },
    Binary { op: BinOp, left: Box<Expr>, right: Box<Expr>, line: usize },
    TypeIs { expr: Box<Expr>, ty: String, line: usize },
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Set { target: Expr, value: Expr, line: usize },
    IncDec { target: Expr, amount: Expr, inc: bool, line: usize },
    Say { exprs: Vec<Expr>, newline: bool, line: usize },
    If { branches: Vec<(Expr, Vec<Stmt>)>, else_body: Option<Vec<Stmt>>, line: usize },
    RepeatRange { var: String, from: Expr, to: Expr, step: Option<Expr>, body: Vec<Stmt>, line: usize },
    RepeatIn { var: String, iter: Expr, body: Vec<Stmt>, line: usize },
    RepeatTimes { count: Expr, body: Vec<Stmt>, line: usize },
    RepeatWhile { cond: Expr, body: Vec<Stmt>, line: usize },
    Define { name: String, params: Vec<String>, body: Vec<Stmt>, line: usize },
    Give { expr: Option<Expr>, line: usize },
    Attempt { body: Vec<Stmt>, err_name: String, recover: Vec<Stmt>, line: usize },
    Raise { expr: Expr, line: usize },
    Use { modules: Vec<String>, line: usize },
    Break(usize),
    Continue(usize),
    Stop(usize),
    ExprStmt { expr: Expr, line: usize },
}
