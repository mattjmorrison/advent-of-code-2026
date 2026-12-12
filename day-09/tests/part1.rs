use day_09::part1;

#[test]
fn part1_example1() {
    assert_eq!(part1(&"
F-7
|#|
L-J".trim()), 50104);
}

#[test]
fn part1_example2(){
    assert_eq!(part1(&"
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........".trim()), 1853455);

}

#[test]
fn part1_example3(){
    assert_eq!(part1(&"
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J".trim()), 1853455);

}
