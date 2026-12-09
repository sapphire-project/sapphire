use super::{eval_int, eval_str};

#[test]
fn instant_of_epoch_seconds() {
    assert_eq!(eval_int("Instant.of_epoch_seconds(0).epoch_seconds()"), 0);
    assert_eq!(
        eval_int("Instant.of_epoch_seconds(3600).epoch_seconds()"),
        3600
    );
}

#[test]
fn instant_of_epoch_millis() {
    assert_eq!(
        eval_int("Instant.of_epoch_millis(5000).epoch_millis()"),
        5000
    );
}

#[test]
fn instant_parse_roundtrip() {
    let s = eval_str(r#"Instant.parse("1970-01-01T00:00:00Z").to_s()"#);
    assert!(s.contains("1970-01-01"), "got: {}", s);
}

#[test]
fn instant_add_sub_duration() {
    assert_eq!(
        eval_int(
            "d = Duration.of_hours(2)
             t = Instant.of_epoch_seconds(0)
             t.add(d).epoch_seconds()"
        ),
        7200
    );
    assert_eq!(
        eval_int(
            "d = Duration.of_hours(1)
             t = Instant.of_epoch_seconds(7200)
             t.sub(d).epoch_seconds()"
        ),
        3600
    );
}

#[test]
fn instant_in_timezone() {
    let s = eval_str(r#"Instant.of_epoch_seconds(0).in_timezone("UTC").to_s()"#);
    assert!(s.contains("1970"), "got: {}", s);
}

#[test]
fn date_parse() {
    assert_eq!(eval_int(r#"Date.parse("2024-06-01").month()"#), 6);
}

#[test]
fn date_next_prev() {
    assert_eq!(eval_int("Date.of(2024, 1, 31).next_day().month()"), 2);
    assert_eq!(eval_int("Date.of(2024, 2, 1).prev_day().month()"), 1);
}

#[test]
fn zoned_now_utc() {
    let s = eval_str(r#"ZonedDateTime.now("UTC").to_s()"#);
    assert!(s.contains("UTC") || s.contains("+00"), "got: {}", s);
}

#[test]
fn zoned_from_instant() {
    let s = eval_str(
        r#"i = Instant.of_epoch_seconds(0)
           ZonedDateTime.from_instant(i, "UTC").to_s()"#,
    );
    assert!(s.contains("1970"), "got: {}", s);
}

#[test]
fn zoned_spring_forward_gap_raises() {
    use sapphire::compiler::compile;
    use sapphire::lexer::Lexer;
    use sapphire::parser::Parser;
    use sapphire::vm::{Vm, VmError};

    let src = r#"ZonedDateTime.of(2024, 3, 10, 2, 30, 0, "America/New_York")"#;
    let tokens = Lexer::new(src).scan_tokens();
    let stmts = Parser::new(tokens).parse().expect("parse");
    let func = compile(&stmts).expect("compile");
    let mut vm = Vm::new(func, std::path::PathBuf::new());
    vm.load_stdlib().expect("stdlib");
    assert!(
        matches!(vm.run(), Err(VmError::Raised(_))),
        "should raise on impossible time in spring-forward gap"
    );
}
