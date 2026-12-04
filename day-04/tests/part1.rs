use day_04::{part1, breakdown};

#[test]
fn part1_example1() {
    assert_eq!(part1(&"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???".trim()), 16);
}

#[test]
fn part1_example1_test1() {
    assert_eq!(breakdown(&"rgbrgbrgbr").len(), 3)
}

#[test]
fn part1_example1_test2() {
    assert_eq!(breakdown(&"?rv").len(), 2)
}

#[test]
fn part1_example1_test3() {
    assert_eq!(breakdown(&"o??v???y").len(), 5)
}

#[test]
fn part1_example1_test4() {
    assert_eq!(breakdown(&"??bg?v??").len(), 4)
}

#[test]
fn part1_example1_test5() {
    assert_eq!(breakdown(&"??b?????").len(), 1)
}

#[test]
fn part1_example1_test6() {
    assert_eq!(breakdown(&"???").len(), 1)
}
