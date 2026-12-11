use crate::chunk::RuntimeType;
use crate::gc::{GcHeap, GcRef};
use crate::native::value_type_name;
use crate::value::Value;
use crate::vm::{HeapObject, NativeFn, VmValue};

use super::{NativeArity, SapphireMethod};

/// Insert a native method into a `ClassObject`'s method table (like Ruby's `rb_define_method`).
pub fn define_native_method(
    heap: &mut GcHeap<HeapObject>,
    class_ref: GcRef,
    name: &str,
    arity: impl Into<NativeArity>,
    func: NativeFn,
) {
    let NativeArity { min, max } = arity.into();
    match heap.get_mut(class_ref) {
        HeapObject::ClassObject { methods, .. } => {
            methods.insert(
                name.to_string(),
                SapphireMethod::Native {
                    min_arity: min,
                    max_arity: max,
                    func,
                },
            );
        }
        _ => panic!("define_native_method: GcRef is not a ClassObject"),
    }
}

/// Insert a native class method into a `ClassObject`'s class-method table.
pub fn define_native_class_method(
    heap: &mut GcHeap<HeapObject>,
    class_ref: GcRef,
    name: &str,
    arity: impl Into<NativeArity>,
    func: NativeFn,
) {
    let NativeArity { min, max } = arity.into();
    match heap.get_mut(class_ref) {
        HeapObject::ClassObject { class_methods, .. } => {
            class_methods.insert(
                name.to_string(),
                SapphireMethod::Native {
                    min_arity: min,
                    max_arity: max,
                    func,
                },
            );
        }
        _ => panic!("define_native_class_method: GcRef is not a ClassObject"),
    }
}

pub fn runtime_type_display(rt: &RuntimeType) -> String {
    match rt {
        RuntimeType::Named(n) => n.clone(),
        RuntimeType::Literal(Value::Int(n)) => n.to_string(),
        RuntimeType::Literal(Value::Float(n)) => n.to_string(),
        RuntimeType::Literal(Value::Str(s)) => format!("{:?}", s),
        RuntimeType::Literal(Value::Bool(b)) => b.to_string(),
        RuntimeType::Literal(Value::Nil) => "Nil".to_string(),
        RuntimeType::Union(arms) => arms
            .iter()
            .map(runtime_type_display)
            .collect::<Vec<_>>()
            .join(" | "),
    }
}

pub fn value_to_vm_value(v: &Value) -> VmValue {
    match v {
        Value::Int(n) => VmValue::Int(*n),
        Value::Float(n) => VmValue::Float(*n),
        Value::Str(s) => VmValue::Str(s.clone()),
        Value::Bool(b) => VmValue::Bool(*b),
        Value::Nil => VmValue::Nil,
    }
}

pub fn vm_value_matches_literal(value: &VmValue, literal: &Value) -> bool {
    match (value, literal) {
        (VmValue::Int(a), Value::Int(b)) => a == b,
        (VmValue::Float(a), Value::Float(b)) => a == b,
        (VmValue::Str(a), Value::Str(b)) => a == b,
        (VmValue::Bool(a), Value::Bool(b)) => a == b,
        (VmValue::Nil, Value::Nil) => true,
        _ => false,
    }
}

pub fn runtime_type_matches(value: &VmValue, expected: &RuntimeType) -> bool {
    match expected {
        RuntimeType::Named(e) => {
            let actual = value_type_name(value);
            actual == e
                || (e == "Num" && (actual == "Int" || actual == "Float"))
                || (e == "Float" && actual == "Int")
        }
        RuntimeType::Literal(v) => vm_value_matches_literal(value, v),
        RuntimeType::Union(arms) => arms.iter().any(|arm| runtime_type_matches(value, arm)),
    }
}
