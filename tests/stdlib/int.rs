use sapphire::vm::VmError;

use super::{VmValue, eval};
use crate::support::eval_err;

#[test]
fn to_s() {
    assert_eq!(eval("42.to_s()"), VmValue::Str("42".into()));
}

#[test]
fn to_f() {
    assert_eq!(eval("42.to_f()"), VmValue::Float(42.0));
    assert_eq!(eval("3.to_f()"), VmValue::Float(3.0));
}

#[test]
fn abs() {
    assert_eq!(eval("n = -5\nn.abs()"), VmValue::Int(5));
    assert_eq!(eval("5.abs()"), VmValue::Int(5));
}

#[test]
fn times() {
    let src = "sum = 0\n3.times() { |i| sum = sum + i }\nsum";
    assert_eq!(eval(src), VmValue::Int(3));
}

#[test]
fn pow() {
    assert_eq!(eval("2.pow(3)"), VmValue::Int(8));
    assert_eq!(eval("5.pow(0)"), VmValue::Int(1));
    assert_eq!(eval("2.pow(10)"), VmValue::Int(1024));
}

#[test]
fn pow_overflow() {
    match eval_err("2.pow(63)") {
        VmError::Overflow { message, line } => {
            assert_eq!(line, 1);
            assert_eq!(message, "Integer overflow when calculating 2^63");
        }
        err => panic!("Expected RuntimeError, got {:?}", err),
    }
}

#[test]
fn pow_large_exponent() {
    match eval_err("2.pow(4294967296)") {
        VmError::Overflow { message, line } => {
            assert_eq!(line, 1);
            assert_eq!(message, "Exponent 4294967296 is too large for Int.pow");
        }
        err => panic!("Expected overflow, got {:?}", err),
    }
}

#[test]
fn pow_negative_exponent() {
    match eval_err("2.pow(-1)") {
        VmError::TypeError { message, line } => {
            assert_eq!(line, 1);
            assert_eq!(message, "Int.pow expects a non-negative integer exponent");
        }
        err => panic!("Expected overflow, got {:?}", err),
    }
}
