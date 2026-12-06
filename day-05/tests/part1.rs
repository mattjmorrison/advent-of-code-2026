use day_05::{part1, number, mult, div, repl, oct, bksp};

#[test]
fn part1_example1() {
    assert_eq!(part1(&"[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
}

#[test]
fn number_example_zero() {
    assert_eq!(number(0, 9), 9);
}

#[test]
fn number_example_value() {
    assert_eq!(number(8, 9), 89);
}

#[test]
fn multi_example_zero() {
    assert_eq!(mult(0, 9), 0);
}

#[test]
fn multi_example_one() {
    assert_eq!(mult(1, 9), 9);
}

#[test]
fn multi_example_two() {
    assert_eq!(mult(2, 9), 18);
}

#[test]
fn div_example_one() {
    assert_eq!(div(0, 9), 0);
}

#[test]
fn div_example_two() {
    assert_eq!(div(18, 9), 2);
}

#[test]
fn repl_example_one() {
    assert_eq!(repl(8, 8, 9), 9);
}

#[test]
fn repl_example_two() {
    assert_eq!(repl(989, 8, 9), 999);
}

#[test]
fn oct_example_one() {
    assert_eq!(oct(123), 173)
}

#[test]
fn bksp_example_one() {
    assert_eq!(bksp(26), 2);
}

#[test]
fn bksp_example_two() {
    assert_eq!(bksp(2), 0);
}
