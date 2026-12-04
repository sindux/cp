use std::{cmp::{Ordering, Reverse}, collections::{BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque}, fmt::Debug, fs, io::{self, BufRead}, iter::FlatMap, str::FromStr};

pub fn read(f: String) -> Vec<String>
{
    let input = io::BufReader::new(fs::File::open(f).expect("Error reading input file"));
    input
        .lines()
        .map(|line| line.expect("Error reading input line"))
        .collect()
}

#[allow(dead_code)]
fn vs2vvc(grid: Vec<String>) -> Vec<Vec<char>> {
    grid.iter().map(|l|l.chars().collect())
        .collect()
}

#[allow(dead_code)]
fn ss2vvc(grid: &[&str]) -> Vec<Vec<char>> {
    grid.iter().map(|l|l.chars().collect())
        .collect()
}

#[allow(dead_code)]
fn vvc_find(grid: &[Vec<char>], what: char) -> (usize, usize) {
    for (y, row) in grid.iter().enumerate() {
        for (x, ch) in row.iter().enumerate() {
            if *ch == what {
                return (y,x)
            }
        }
    }
    panic!("Cannot find {what} in {}", vvc2str(grid));
}

#[allow(dead_code)]
fn vvc2str(grid: &[Vec<char>]) -> String {
    grid.iter().map(|l|l.iter().collect::<String>())
        .collect::<Vec<_>>().join("\n")
}

#[allow(dead_code)]
fn vvu2str(grid: &[Vec<u8>]) -> String {
    grid.iter().map(|l|l.iter().map(|&c|(c+b'0') as char).collect::<String>())
        .collect::<Vec<_>>().join("\n")

}


#[allow(dead_code)]
fn ss2vs(sliceofstr: &[&str]) -> Vec<String> {
    sliceofstr.iter().map(|&s|s.to_owned()).collect()
}

fn d1(input: Vec<String>, top: bool) -> String {
    let count: HashMap<i32, i32> = input.into_iter()
        .map(|i| i.parse::<i32>().unwrap())
        .fold(HashMap::new(), |mut c, i| {
            c.entry(i)
            .and_modify(|e| *e += 1)
            .or_insert(1);
            c
    });

    let mut kv = count.into_iter().collect::<Vec<_>>();
    if top {
        kv.sort_unstable_by_key(|(_,v)| Reverse(*v));
    } else {
        kv.sort_unstable_by_key(|(_,v)| *v);
    }
    kv.iter().take(3).map(|(n,_)| *n).product::<i32>().to_string()
}

pub fn d1a(input: Vec<String>) -> String {
    d1(input, true)
}

pub fn d1b(input: Vec<String>) -> String {
    d1(input, false)
}