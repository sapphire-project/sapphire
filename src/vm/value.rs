use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;

use crate::{
    chunk::{Constant, Function},
    gc::GcRef,
};

use super::NativeFn;

/// Inclusive arity bounds for a [`SapphireMethod::Native`] (`min`..=`max` arguments).
#[derive(Clone, Copy)]
pub struct NativeArity {
    pub min: usize,
    pub max: usize,
}

impl From<usize> for NativeArity {
    fn from(n: usize) -> Self {
        Self { min: n, max: n }
    }
}

impl NativeArity {
    /// Sentinel `max` meaning “no upper bound” (arity is `min` or more).
    pub const VARIADIC_MAX: usize = usize::MAX;

    pub fn at_least(min: usize) -> Self {
        Self {
            min,
            max: Self::VARIADIC_MAX,
        }
    }
}

/// A method that lives in a `ClassObject` method table.
#[derive(Clone)]
pub enum SapphireMethod {
    Bytecode(VmMethod),
    Native {
        min_arity: usize,
        max_arity: usize,
        func: NativeFn,
    },
}

/// The heap-allocated cell shared between a closure and the variable it captures.
/// While the captured variable is still live on the stack the upvalue is "open"
/// (holds a stack index).  When the enclosing frame returns the upvalue is
/// "closed": the value is copied out of the stack into the cell itself.
#[derive(Debug, Clone)]
pub enum UpvalueState {
    Open(usize), // index into Vm::stack
    Closed(VmValue),
}

#[derive(Debug, Clone)]
pub struct Upvalue(pub Rc<RefCell<UpvalueState>>);

impl Upvalue {
    pub(super) fn new_open(stack_idx: usize) -> Self {
        Upvalue(Rc::new(RefCell::new(UpvalueState::Open(stack_idx))))
    }
}

impl PartialEq for Upvalue {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Display for VmValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            VmValue::Int(n) => write!(f, "{}", n),
            VmValue::Float(n) => write!(f, "{}", n),
            VmValue::Str(s) => write!(f, "{}", s),
            VmValue::Bool(b) => write!(f, "{}", b),
            VmValue::Nil => write!(f, "nil"),
            VmValue::Function(func) => write!(f, "<fn {}>", func.name),
            VmValue::Closure { function, .. } => write!(f, "<fn {}>", function.name),
            VmValue::List(_) => write!(f, "<list>"),
            VmValue::Map(_) => write!(f, "<map>"),
            VmValue::Set(_) => write!(f, "<set>"),
            VmValue::Range { from, to } => write!(f, "{}..{}", from, to),
            VmValue::Class { name, .. } => write!(f, "<class {}>", name),
            VmValue::Instance { class_name, .. } => write!(f, "#<{}>", class_name),
            VmValue::ClassObj(_, name) => write!(f, "{}", name),
        }
    }
}

/// Values that live on the VM stack.
#[derive(Debug, Clone)]
pub enum VmValue {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    Nil,
    /// A bare function value (no upvalues).  Used only when a Function constant
    /// is loaded directly via `OpCode::Constant`; the compiler always uses
    /// `OpCode::Closure` instead.
    Function(Rc<Function>),
    /// A closure: a function paired with its captured upvalues.
    Closure {
        function: Rc<Function>,
        upvalues: Vec<Upvalue>,
    },
    List(GcRef),
    Map(GcRef),
    Set(GcRef),
    Range {
        from: i64,
        to: i64,
    },
    /// A compiled class: holds the static field list (with defaults) and the method table.
    Class {
        name: String,
        #[allow(dead_code)]
        superclass: Option<String>,
        /// True if declared `abstract class` (uninstantiable regardless of method coverage).
        declared_abstract: bool,
        /// Abstract instance method names not yet implemented (for concrete classes that omit methods).
        remaining_abstract: Vec<String>,
        fields: Vec<(String, VmValue)>,
        methods: Rc<HashMap<String, VmMethod>>,
        class_methods: Rc<HashMap<String, VmMethod>>,
        /// Nested class definitions, accessible as `Outer.Inner`.
        namespace: Rc<HashMap<String, VmValue>>,
    },
    /// A live instance of a class.
    Instance {
        class_name: String,
        #[allow(dead_code)]
        ancestor_chain: Rc<Vec<String>>,
        fields: GcRef,
        methods: Rc<HashMap<String, VmMethod>>,
    },
    /// A heap-allocated class object in the Ruby-style object model.
    ClassObj(GcRef, String),
}

/// A compiled method: a function together with any upvalues it closed over,
/// and the name of the class that originally defined it (used by `super`).
#[derive(Debug, Clone)]
pub struct VmMethod {
    pub function: Rc<Function>,
    pub upvalues: Vec<Upvalue>,
    /// Name of the class this method was defined in; empty for block closures.
    pub defined_in: String,
    pub private: bool,
}

impl PartialEq for VmValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (VmValue::Int(a), VmValue::Int(b)) => a == b,
            (VmValue::Float(a), VmValue::Float(b)) => a == b,
            (VmValue::Str(a), VmValue::Str(b)) => a == b,
            (VmValue::Bool(a), VmValue::Bool(b)) => a == b,
            (VmValue::Nil, VmValue::Nil) => true,
            (VmValue::Function(a), VmValue::Function(b)) => Rc::ptr_eq(a, b),
            (VmValue::Closure { function: f1, .. }, VmValue::Closure { function: f2, .. }) => {
                Rc::ptr_eq(f1, f2)
            }
            (VmValue::List(a), VmValue::List(b)) => a == b,
            (VmValue::Map(a), VmValue::Map(b)) => a == b,
            (VmValue::Set(a), VmValue::Set(b)) => a == b,
            (VmValue::Range { from: f1, to: t1 }, VmValue::Range { from: f2, to: t2 }) => {
                f1 == f2 && t1 == t2
            }
            (VmValue::Instance { fields: f1, .. }, VmValue::Instance { fields: f2, .. }) => {
                f1 == f2
            }
            (VmValue::ClassObj(a, _), VmValue::ClassObj(b, _)) => a == b,
            _ => false,
        }
    }
}

impl From<&Constant> for VmValue {
    fn from(c: &Constant) -> Self {
        match c {
            Constant::Int(n) => VmValue::Int(*n),
            Constant::Float(n) => VmValue::Float(*n),
            Constant::Str(s) => VmValue::Str(s.clone()),
            Constant::Bool(b) => VmValue::Bool(*b),
            Constant::Nil => VmValue::Nil,
            Constant::Function(func) => VmValue::Function(func.clone()),
            Constant::ClassDesc { .. } => panic!("ClassDesc cannot be used as a stack value"),
            Constant::LexicalClassScope { .. } => {
                panic!("LexicalClassScope cannot be used as a stack value")
            }
        }
    }
}
