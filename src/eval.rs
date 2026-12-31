use crate::ast::*;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    String(String),
    Int(i64),
    Bool(bool),
    Array(Vec<Value>),
    Map(HashMap<String, Value>),
    Null,
}

impl Value {
    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Bool(b)   => *b,
            Value::Int(n)    => *n != 0,
            Value::String(s) => !s.is_empty(),
            Value::Array(a)  => !a.is_empty(),
            Value::Map(m)    => !m.is_empty(),
            Value::Null      => false,
        }
    }
}

pub struct Evaluator {
    scopes: Vec<HashMap<String, Value>>,
}

impl Evaluator {
    pub fn new(context: HashMap<String, Value>) -> Self {
        Self {
            scopes: vec![context],
        }
    }

    fn get_var(&self, name: &str) -> Option<Value> {
        for scope in self.scopes.iter().rev() {
            if let Some(val) = scope.get(name) {
                return Some(val.clone());
            }
        }
        None
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn set_local(&mut self, name: String, value: Value) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, value);
        }
    }

    pub fn render(&mut self, template: &Template) -> Result<String, String> {
        let mut output = String::new();
        for node in template {
            match node {
                Node::Text(s) => output.push_str(s),
                Node::Var(expr) => {
                    let val = self.eval_expr(expr)?;
                    match val {
                        Value::String(s) => output.push_str(&s),
                        Value::Int(n)    => output.push_str(&n.to_string()),
                        Value::Bool(b)   => output.push_str(if b { "True" } else { "False" }),
                        Value::Null      => {} // Jinja2 renders None/null as empty
                        _ => return Err(format!("Cannot render complex type {:?}", val)),
                    }
                }
                Node::For { target, iterable, body } => {
                    let iter_val = self.eval_expr(iterable)?;
                    match iter_val {
                        Value::Array(items) => {
                            let len = items.len();
                            for (i, item) in items.into_iter().enumerate() {
                                self.push_scope();
                                self.set_local(target.clone(), item);

                                // Inject loop.* variables
                                let mut loop_map = HashMap::new();
                                loop_map.insert("index0".to_string(), Value::Int(i as i64));
                                loop_map.insert("index".to_string(),  Value::Int(i as i64 + 1));
                                loop_map.insert("first".to_string(),  Value::Bool(i == 0));
                                loop_map.insert("last".to_string(),   Value::Bool(i == len - 1));
                                self.set_local("loop".to_string(), Value::Map(loop_map));

                                output.push_str(&self.render(body)?);
                                self.pop_scope();
                            }
                        }
                        Value::Null => {} // Missing iterable = skip loop (Jinja2 behavior)
                        _ => return Err(format!("Expected array for loop, got {:?}", iter_val)),
                    }
                }
                Node::If { cases, else_body } => {
                    let mut matched = false;
                    for (cond, body) in cases {
                        let val = self.eval_expr(cond)?;
                        if val.is_truthy() {
                            output.push_str(&self.render(body)?);
                            matched = true;
                            break;
                        }
                    }
                    if !matched {
                        if let Some(body) = else_body {
                            output.push_str(&self.render(body)?);
                        }
                    }
                }
                Node::Set { name, expr } => {
                    // {% set name = expr %} — assigns into the current scope.
                    // If blocks don't push scopes, so this correctly modifies
                    // the enclosing for-loop scope (or root scope) as Jinja2 does.
                    let val = self.eval_expr(expr)?;
                    if let Some((base, field)) = name.split_once('.') {
                        let scope = self.scopes.iter_mut().rev().find(|s| s.contains_key(base))
                            .ok_or_else(|| format!("unknown namespace {name}"))?;
                        if !scope.contains_key(&format!("@{base}")) {
                            return Err(format!("not a namespace: {name}"));
                        }
                        if let Some(Value::Map(fields)) = scope.get_mut(base) {
                            fields.insert(field.to_owned(), val);
                        }
                    } else {
                        // Marker keys cannot collide with template identifiers.
                        if let Some(scope) = self.scopes.last_mut() {
                            let marker = format!("@{name}");
                            if matches!(expr, Expr::Call(f, _) if f == "namespace") {
                                scope.insert(marker, Value::Bool(true));
                            } else {
                                scope.remove(&marker);
                            }
                        }
                        self.set_local(name.clone(), val);
                    }
                }
            }
        }
        Ok(output)
    }

    fn eval_expr(&self, expr: &Expr) -> Result<Value, String> {
        match expr {
            Expr::StringLit(s) => Ok(Value::String(s.clone())),
            Expr::IntLit(n)    => Ok(Value::Int(*n)),
            Expr::BoolLit(b)   => Ok(Value::Bool(*b)),
            Expr::Var(name)    => Ok(self.get_var(name).unwrap_or(Value::Null)),

            Expr::Not(inner) => {
                let val = self.eval_expr(inner)?;
                Ok(Value::Bool(!val.is_truthy()))
            }

            Expr::Attribute(obj, attr) => {
                let val = self.eval_expr(obj)?;
                match val {
                    Value::Map(m) => Ok(m.get(attr).cloned().unwrap_or(Value::Null)),
                    // Graceful degradation: attribute access on non-map returns Null
                    _ => Ok(Value::Null),
                }
            }

            Expr::Index(obj, idx) => {
                let val     = self.eval_expr(obj)?;
                let idx_val = self.eval_expr(idx)?;
                match (val, idx_val) {
                    // Map key access: map['key']
                    (Value::Map(m), Value::String(s)) => {
                        Ok(m.get(&s).cloned().unwrap_or(Value::Null))
                    }
                    // Array access with integer (including negative)
                    (Value::Array(a), Value::Int(i)) => {
                        let len = a.len() as i64;
                        let idx = if i < 0 { len + i } else { i };
                        if idx < 0 || idx >= len {
                            Err(format!("Index {} out of bounds (len={})", i, len))
                        } else {
                            Ok(a[idx as usize].clone())
                        }
                    }
                    // Array access with string that parses as integer
                    (Value::Array(a), Value::String(s)) => {
                        if let Ok(i) = s.parse::<usize>() {
                            a.get(i)
                                .cloned()
                                .ok_or_else(|| format!("Index {} out of bounds", i))
                        } else {
                            Err(format!("Array index must be integer, got '{}'", s))
                        }
                    }
                    (v, i) => Err(format!("Invalid index access: {:?}[{:?}]", v, i)),
                }
            }

            Expr::BinOp(lhs_expr, op, rhs_expr) => {
                let l = self.eval_expr(lhs_expr)?;
                if matches!(op, BinOp::And) && !l.is_truthy() {
                    return Ok(l);
                }
                if matches!(op, BinOp::Or) && l.is_truthy() {
                    return Ok(l);
                }
                let r = self.eval_expr(rhs_expr)?;
                match op {
                    BinOp::Eq  => Ok(Value::Bool(l == r)),
                    BinOp::Ne  => Ok(Value::Bool(l != r)),
                    BinOp::And => Ok(Value::Bool(l.is_truthy() && r.is_truthy())),
                    BinOp::Or  => Ok(Value::Bool(l.is_truthy() || r.is_truthy())),
                    BinOp::Lt => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a < b)),
                        _ => Ok(Value::Bool(false)),
                    },
                    BinOp::Gt => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a > b)),
                        _ => Ok(Value::Bool(false)),
                    },
                    BinOp::Le => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a <= b)),
                        _ => Ok(Value::Bool(false)),
                    },
                    BinOp::Ge => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Bool(a >= b)),
                        _ => Ok(Value::Bool(false)),
                    },
                    BinOp::Add => match (l, r) {
                        (Value::String(s1), Value::String(s2)) => Ok(Value::String(s1 + &s2)),
                        (Value::Int(a), Value::Int(b))         => Ok(Value::Int(a + b)),
                        (l, r) => Err(format!("'+' unsupported for {:?} and {:?}", l, r)),
                    },
                    BinOp::Sub => match (l, r) {
                        (Value::Int(a), Value::Int(b)) => Ok(Value::Int(a - b)),
                        (l, r) => Err(format!("'-' unsupported for {:?} and {:?}", l, r)),
                    },
                    BinOp::Mod => match (l, r) {
                        (Value::Int(a), Value::Int(b)) if b != 0 => Ok(Value::Int(a % b)),
                        (Value::Int(_), Value::Int(0)) => Err("Modulo by zero".to_string()),
                        (l, r) => Err(format!("'%' unsupported for {:?} and {:?}", l, r)),
                    },
                    BinOp::In => match (l, r) {
                        (Value::String(key), Value::Map(m))      => Ok(Value::Bool(m.contains_key(&key))),
                        (val, Value::Array(a))                   => Ok(Value::Bool(a.contains(&val))),
                        (Value::String(needle), Value::String(h)) => Ok(Value::Bool(h.contains(needle.as_str()))),
                        _ => Ok(Value::Bool(false)),
                    },
                    BinOp::NotIn => match (l, r) {
                        (Value::String(key), Value::Map(m))      => Ok(Value::Bool(!m.contains_key(&key))),
                        (val, Value::Array(a))                   => Ok(Value::Bool(!a.contains(&val))),
                        (Value::String(needle), Value::String(h)) => Ok(Value::Bool(!h.contains(needle.as_str()))),
                        _ => Ok(Value::Bool(true)),
                    },
                }
            }

            Expr::Filter(inner, name, args) => {
                let val = self.eval_expr(inner)?;
                match name.as_str() {
                    "strip" | "lstrip" | "rstrip" | "split" => self.string_method(name, val, args),
                    "first" | "last" => {
                        let first = name == "first";
                        match val {
                            Value::Array(items) => Ok(if first { items.first() } else { items.last() }
                                .cloned().unwrap_or(Value::Null)),
                            Value::String(s) => Ok(if first { s.chars().next() } else { s.chars().next_back() }
                                .map(|c| Value::String(c.to_string())).unwrap_or(Value::Null)),
                            _ => Err(format!("{name} requires a sequence")),
                        }
                    }
                    "trim" => match val {
                        Value::String(s) => Ok(Value::String(s.trim().to_string())),
                        _ => Err(format!("unsupported type for {name}")),
                    },
                    "default" | "d" => {
                        let is_falsy = matches!(&val, Value::Null)
                            || matches!(&val, Value::String(s) if s.is_empty());
                        if is_falsy {
                            if let Some(default_expr) = args.first() {
                                self.eval_expr(default_expr)
                            } else {
                                Ok(Value::String(String::new()))
                            }
                        } else {
                            Ok(val)
                        }
                    }
                    "upper" => match val {
                        Value::String(s) => Ok(Value::String(s.to_uppercase())),
                        _ => Err(format!("unsupported type for {name}")),
                    },
                    "lower" => match val {
                        Value::String(s) => Ok(Value::String(s.to_lowercase())),
                        _ => Err(format!("unsupported type for {name}")),
                    },
                    "length" | "count" => match &val {
                        Value::String(s)  => Ok(Value::Int(s.chars().count() as i64)),
                        Value::Array(a)   => Ok(Value::Int(a.len() as i64)),
                        _ => Ok(Value::Int(0)),
                    },
                    _ => Err(format!("unsupported filter {name}")),
                }
            }

            Expr::Call(name, args) if name == "::" => match self.eval_expr(&args[1])? {
                Value::Int(step) => self.slice(&args[0], step),
                _ => Err("slice step must be an integer".into()),
            },
            Expr::Call(name, args) if name == "namespace" => {
                let mut fields = HashMap::new();
                for arg in args {
                    let Expr::Call(key, values) = arg else {
                        return Err("namespace requires keyword arguments".into());
                    };
                    let field = key.strip_prefix('=').ok_or("namespace requires keyword arguments")?;
                    if fields.insert(field.to_owned(), self.eval_expr(&values[0])?).is_some() {
                        return Err(format!("duplicate namespace field {field}"));
                    }
                }
                Ok(Value::Map(fields))
            }
            Expr::Call(name, args) if name == "raise_exception" || name == "strftime_now" => {
                let [arg] = args.as_slice() else {
                    return Err(format!("{name} requires one string argument"));
                };
                let Value::String(text) = self.eval_expr(arg)? else {
                    return Err(format!("{name} requires a string"));
                };
                if name == "raise_exception" {
                    return Err(format!("raise_exception: {text}"));
                }
                let Some(Value::Int(seconds)) = self.get_var("@clock") else {
                    return Err("strftime_now: missing clock".into());
                };
                let now = chrono::DateTime::from_timestamp(seconds, 0)
                    .ok_or("strftime_now: time out of range")?;
                let mut output = String::new();
                std::fmt::write(&mut output, format_args!("{}", now.format(&text)))
                    .map_err(|_| format!("strftime_now: invalid format {text}"))?;
                Ok(Value::String(output))
            }
            Expr::Call(name, _) => Err(format!("unsupported function {name}")),

            Expr::Ternary(cond, then_val, else_val) => {
                let c = self.eval_expr(cond)?;
                if c.is_truthy() {
                    self.eval_expr(then_val)
                } else {
                    self.eval_expr(else_val)
                }
            }

            Expr::IsTest(inner, negated, test_name) => {
                let val = self.eval_expr(inner)?;
                let result = match test_name.as_str() {
                    "defined"         => !matches!(val, Value::Null),
                    "undefined"       =>  matches!(val, Value::Null),
                    "none" | "None"   =>  matches!(val, Value::Null),
                    "string"          =>  matches!(val, Value::String(_)),
                    "integer" | "number" => matches!(val, Value::Int(_)),
                    "boolean"         =>  matches!(val, Value::Bool(_)),
                    "iterable" | "sequence" => matches!(val, Value::Array(_) | Value::String(_)),
                    "mapping"         =>  matches!(val, Value::Map(_)),
                    "true"            =>  val.is_truthy(),
                    "false"           => !val.is_truthy(),
                    _ => return Err(format!("unsupported test {test_name}")),
                };
                Ok(Value::Bool(if *negated { !result } else { result }))
            }

            Expr::Slice(..) => self.slice(expr, 1),
        }
    }
    fn slice(&self, expr: &Expr, step: i64) -> Result<Value, String> {
        let Expr::Slice(target, start, end) = expr else {
            return Err("invalid slice".into());
        };
        if step == 0 {
            return Err("slice step cannot be zero".into());
        }
        let value = self.eval_expr(target)?;
        let len = match &value {
            Value::Array(items) => items.len(),
            Value::String(s) => s.chars().count(),
            _ => return Err("unsupported slice target".into()),
        } as i64;
        let (low, high) = if step > 0 { (0, len) } else { (-1, len - 1) };
        let bound = |arg: &Option<Box<Expr>>, default| {
            let Some(arg) = arg else { return Ok(default) };
            match self.eval_expr(arg)? {
                Value::Int(n) => Ok((if n < 0 { len + n } else { n }).clamp(low, high)),
                _ => Err(String::from("slice bound must be an integer")),
            }
        };
        let first = bound(start, if step > 0 { low } else { high })?;
        let stop = bound(end, if step > 0 { high } else { low })?;
        let indices = std::iter::successors(Some(first), |n| n.checked_add(step))
            .take_while(|&n| if step > 0 { n < stop } else { n > stop })
            .map(|n| n as usize);
        match value {
            Value::Array(items) => Ok(Value::Array(indices.map(|i| items[i].clone()).collect())),
            Value::String(s) => {
                let chars: Vec<_> = s.chars().collect();
                Ok(Value::String(indices.map(|i| chars[i]).collect()))
            }
            _ => unreachable!(),
        }
    }
    fn string_method(&self, name: &str, value: Value, args: &[Expr]) -> Result<Value, String> {
        let Value::String(s) = value else {
            return Err(format!("{name} requires a string"));
        };
        let param = match args.first().map(|arg| self.eval_expr(arg)).transpose()? {
            Some(Value::String(text)) => Some(text),
            None => None,
            _ => return Err(format!("{name} requires a string argument")),
        };
        let matches = |c: char| param.as_ref().map_or_else(|| c.is_whitespace(), |set| set.contains(c));
        let text = match name {
            "strip" => s.trim_matches(matches),
            "lstrip" => s.trim_start_matches(matches),
            "rstrip" => s.trim_end_matches(matches),
            "split" => {
                let item = |part: &str| Value::String(part.to_owned());
                return Ok(Value::Array(match param.as_deref() {
                    Some("") => return Err("split separator is empty".into()),
                    Some(sep) => s.split(sep).map(item).collect(),
                    None => s.split_whitespace().map(item).collect(),
                }));
            }
            _ => return Err(format!("unsupported method {name}")),
        };
        Ok(Value::String(text.to_owned()))
    }
}
