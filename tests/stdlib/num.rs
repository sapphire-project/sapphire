use super::{VmValue, eval};

#[test]
fn negative() {
    assert_eq!(eval("(-1.0).negative?()"), VmValue::Bool(true));
    assert_eq!(eval("1.negative?()"), VmValue::Bool(false));
}

#[test]
fn type_annotation_accepts_int_and_float() {
    let src = "def double(x: Num) { x + x }\ndouble(3)";
    assert_eq!(eval(src), VmValue::Int(6));

    let src2 = "def double(x: Num) { x + x }\ndouble(1.5)";
    assert_eq!(eval(src2), VmValue::Float(3.0));
}
