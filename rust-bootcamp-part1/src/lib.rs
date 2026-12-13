// src/lib.rs

use rand::Rng;
use std::fmt;

// ---------- 1. BASICS ----------
pub fn greet(name: &str) -> String {
    // return "Hello, <name>!"
    format!("Hello, {}!", name)
}

pub fn sum(nums: &[i32]) -> i32 {
    // sum all elements using an iterator
    nums.iter().sum()
    
}

pub fn flip(b: bool) -> bool {
    // return the opposite boolean
    !b
}

// ---------- 2. OWNERSHIP & BORROWING ----------
pub fn take_ownership(s: String) -> usize {
    // return the length of s (taking ownership)
    // hint: no borrowing here; s moves in
    s.len()
}

pub fn borrow_first_char(s: &str) -> Option<char> {
    // return the first char without taking ownership
    s.chars().next()
}

pub fn push_exclamation(s: &mut String) {
    // mutate s by appending a single '!' character
    s.push('!');
}

// ---------- 3. STRUCTS, ENUMS, METHODS ----------
// Derive explanations:
// - Debug: print Point with {:?}.
// - Clone: create an explicit copy of a Point.
// - Copy: allow implicit, value-style copies.
// - PartialEq: compare Points with == and !=.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

// Display formats a point for user-readable output.
impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

impl Point {
    pub fn distance_to(&self, other: &Point) -> f64 {
        //  Euclidean distance
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }

    pub fn origin() -> Self {
        Self { x: 0.0, y: 0.0 }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Circle { center: Point, radius: f64 },
    Rect { top_left: Point, w: f64, h: f64 },
    Triangle { a: Point, b: Point, c: Point },
}

impl Shape {
    pub fn area(&self) -> f64 {
        // match on self, compute area
        match self {
            Shape::Circle { radius, .. } => {
                std::f64::consts::PI * radius * radius
            }
            Shape::Rect { w, h, .. } => w * h,
            Shape::Triangle { a, b, c } => {
                // Shoelace formula: half the absolute determinant sum.
                let twice_area =
                    (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y)).abs();
                twice_area / 2.0
            }
        }
    }
}

// ---------- 4. TRAITS & GENERICS ----------
pub trait Plottable {
    fn x(&self) -> f64;
    fn y(&self) -> f64;
}

impl Plottable for Point {
    fn x(&self) -> f64 { self.x }
    fn y(&self) -> f64 { self.y }
}

impl Plottable for (f64, f64) {
    fn x(&self) -> f64 { self.0 }
    fn y(&self) -> f64 { self.1 }
}

// Return a reference to the item farthest from the origin.
// Note the explicit lifetime tying the returned reference to the input slice.
pub fn furthest_from_origin<T: Plottable>(items: &[T]) -> Option<&T> {
    // TODO: iterate, compute squared distance, track max, return reference
    items.iter().max_by(|a, b| {
        let dist_a = a.x() * a.x() + a.y() * a.y();
        let dist_b = b.x() * b.x() + b.y() * b.y();

        dist_a.total_cmp(&dist_b)
    })}

/// Returns the item with the smallest key.
///
/// The closure is applied to each item; the item, not the key, is returned
/// as an owned reference into the input slice.
pub fn min_by_key<T, K, F>(items: &[T], mut key: F) -> Option<&T>
where
    K: PartialOrd,
    F: FnMut(&T) -> K,
{
    let mut iter = items.iter();
    let mut smallest = iter.next()?;
    let mut smallest_key = key(smallest);

    for item in iter {
        let item_key = key(item);
        if item_key.partial_cmp(&smallest_key) == Some(std::cmp::Ordering::Less) {
            smallest = item;
            smallest_key = item_key;
        }
    }

    Some(smallest)
}

// ---------- 5. ERRORS & OPTION/RESULT ----------
pub fn parse_port(s: &str) -> Result<u16, String> {
    // parse string into u16; map errors into a friendly String
    // hint: use s.parse::<u16>()
     s.parse::<u16>()
        .map_err(|_| format!("Invalid port: {}", s))
}

// ---------- 6. ITERATORS & CLOSURES ----------
pub fn even_squares(n: u32) -> Vec<u32> {
    // all even numbers from 0..=n, squared, collected to Vec
    // hint: (0..=n).filter(...).map(...).collect()
    (0..=n)
        .filter(|num| num % 2 == 0)
        .map(|num| num * num)
        .collect()
}

// ---------- 7. USING A CRATE (rand) ----------
pub fn roll_dice(sides: u8) -> u8 {
    // return a value in 1..=sides using rand::Rng
    // note: assume sides >= 1
     let mut rng = rand::thread_rng();
    rng.gen_range(1..=sides)
}

