use rust_bootcamp_part1::*;

#[test]
fn furthest_generic() {
    let pts = [
        Point { x: 1.0, y: 1.0 },
        Point { x: -5.0, y: 0.0 },
        Point { x: 2.0, y: 2.0 },
    ];
    let res = furthest_from_origin(&pts).unwrap();
    assert_eq!(*res, Point { x: -5.0, y: 0.0 });

    let tuples = [(0.0, 1.0), (3.0, 4.0), (2.0, 0.0)];
    let res2 = furthest_from_origin(&tuples).unwrap();
    assert_eq!(*res2, (3.0, 4.0));
}

#[test]
fn min_by_key_generic() {
    let pts = [
        Point { x: 10.0, y: 0.0 },
        Point { x: 3.0, y: 4.0 },
        Point { x: -2.0, y: 1.0 },
    ];
    let res = min_by_key(&pts, |point| point.y).unwrap();
    assert_eq!(*res, Point { x: 10.0, y: 0.0 });

    let tuples = [(3, "c"), (1, "a"), (2, "b")];
    let res2 = min_by_key(&tuples, |tuple| tuple.0).unwrap();
    assert_eq!(*res2, (1, "a"));
}

