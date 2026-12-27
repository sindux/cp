#[allow(unused_imports)]
use std::{cmp::{Ordering, Reverse}, collections::{BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque}, fmt::Debug, fs, io::{self, BufRead}, iter::FlatMap, str::FromStr};
use regex::Regex;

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
fn vvc_find(grid: &[Vec<char>], what: char) -> Vec<(usize, usize)> {
    let mut ans = vec![];
    for (y, row) in grid.iter().enumerate() {
        for (x, ch) in row.iter().enumerate() {
            if *ch == what {
                ans.push((y,x));
            }
        }
    }
    ans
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

pub fn d2a(input: Vec<String>) -> String {
    let waypoints = "roygbv";
    let mut dist = 0;
    let mut pos = 0;
    for i in input[0].chars() {
        let mut next = waypoints.find(i).unwrap();
        if next <= pos {
            next += waypoints.len();
        }
        dist += (next as i32 - pos as i32).abs();
        pos = next % waypoints.len();
    }
    dist.to_string()
}

pub fn d2b(input: Vec<String>) -> String {
    let waypoints = "roygbv";
    let mut totaldist = 0;
    let mut program = input[0].chars();
    let mut program_left = program.clone().fold(HashMap::new(), |mut p, c| {
        p.entry(c).and_modify(|e| *e += 1).or_insert(1);
        p
    });

    fn next_farthest(waypoints: &str,cur: char) -> Vec<(char, i32)> {
        let mut next = Vec::new();

        let curpos = waypoints.find(cur).unwrap();
        for c in waypoints.chars() {
            let mut nextpos = waypoints.find(c).unwrap();
            if nextpos <= curpos {
                nextpos +=  waypoints.len();
            }
            next.push((c, nextpos as i32 - curpos as i32));
        }
        next.sort_unstable_by_key(|(_,dist)| Reverse(*dist));
        next
    }

    let farthest = waypoints.chars().fold(HashMap::new(), |mut nexts, c| {
        nexts.insert(c, next_farthest(waypoints, c));
        nexts
    });

    let mut cur = program.next().unwrap();
    while !program_left.is_empty() {
        let next = farthest.get(&cur).unwrap();
        for (c, dist) in next {
            if program_left.contains_key(c) {
                program_left.entry(*c).and_modify(|e| *e -= 1);
                if program_left[c] == 0 {
                    program_left.remove(c);
                }
                totaldist += dist;
                cur = *c;
                break;
            }
        }
    }
    totaldist.to_string()
}

pub fn d3a(input: Vec<String>) -> String {
    let grid = vs2vvc(input);
    let trees: HashSet<(usize, usize)> = grid.iter().enumerate()
        .flat_map(|(y, row)| {
            row.iter().enumerate()
                .filter(|&(_, ch)| *ch == '#')
                .map(move |(x, _)| (y, x))
        }).collect();
    let treeys: HashSet<usize> = trees.iter().map(|(y, _)| *y).collect();
    let mut count = 0;
    for (y1, x1) in &trees {
        for y2 in &treeys {
            if *y2>*y1 {
                let height = *y2 - *y1;
                let x2 = *x1 + height;
                let topright = (*y1, x2);
                let bottomleft = (*y2, *x1);
                let bottomright = (*y2, x2);
                if trees.contains(&topright) && trees.contains(&bottomleft) && trees.contains(&bottomright) {
                    count+=1;
                }
            }
        }
    }
    count.to_string()
}

pub fn d3b(input: Vec<String>) -> String {
    let grid = vs2vvc(input);
    let trees: HashSet<(i32, i32)> = grid.iter().enumerate()
        .flat_map(|(y, row)| {
            row.iter().enumerate()
                .filter(|&(_, ch)| *ch == '#')
                .map(move |(x, _)| (y as i32, x as i32))
        }).collect();
    let mut count = 0;
    for (y1, x1) in &trees {
        for (y2, x2) in &trees {
            if *y2>=*y1 && *x2>=*x1 {
                let topright = (*y2, *x2);
                let xdist = x2 - x1;
                let ydist = y2 - y1;
                if xdist+ydist==0 || xdist==0 {continue;}
                let bottomright = (*y2 + xdist, *x2-ydist);
                let bottomleft = (*y1+xdist, x1-ydist);
                if trees.contains(&topright) && trees.contains(&bottomleft) && trees.contains(&bottomright) {
                    count+=1;
                }
            }
        }
    }
    count.to_string()
}


fn d4(s: &str) -> usize {
    let cnt: HashMap<char, Vec<usize>> = s.chars().enumerate().fold(HashMap::new(), |mut h, (i, c)| {
        if c != '?' {
            let e = h.entry(c).or_default();
            e.push(i);
        }
        h
    });
    if cnt.len() <= 1 {
        return 1
    }

    'partloop: for part in 2..s.len() {
        let newposforchar: Vec<HashSet<usize>> = cnt.iter().map(|(_, v)| {
            v.iter().map(|pos| pos%part).collect()
        }).collect();
        // make sure each char is mapped to uniq location
        
        let mut used = HashSet::new();
        for p in newposforchar {
            if p.intersection(&used).count() > 0 {
                continue 'partloop;
            }
            used.extend(p);
        }
        return part
    }
    s.len()
}

pub fn d4a(input: Vec<String>) -> String {
    //7421 too low
    //8759 too high

    input.iter().map(|f|d4(f)).sum::<usize>().to_string()
}

pub fn d4b(input: Vec<String>) -> String {
   d4(&input.concat()).to_string()
}

#[derive(Debug)]
enum Ops {
    Num(i32),
    Mul(i32),
    Div(i32),
    Repl(i32, i32),
    Oct,
    Bksp
}

#[derive(Debug, Clone, Copy)]
struct D5Calc {
    n: i32,
}

impl D5Calc {
    pub fn new() -> D5Calc {
        D5Calc { n: 0 }
    }

    pub fn apply(&self, op: &Ops) -> D5Calc {
        match op {
            Ops::Num(n) => D5Calc {n: self.n*10 + n},
            Ops::Bksp => D5Calc {n: self.n/10},
            Ops::Div(n) => D5Calc {n: self.n/n},
            Ops::Mul(n) => D5Calc {n: self.n * n},
            Ops::Repl(a, b, ) => {
                if self.n == 0 {
                    return D5Calc {
                        n: if *a == 0 { *b } else { 0 },
                    };
                }
                let mut cur = self.n;
                let mut next = 0;
                let mut mult = 1;
                while cur > 0 {
                    let mut d = cur%10;
                    if d == *a { d = *b };
                    next += d*mult;
                    mult*=10;
                    cur/=10;
                }
                D5Calc {n: next}
            },
            Ops::Oct => {
                let mut cur = self.n;
                let mut next = 0;
                let mut mult = 1;
                while cur > 0 {
                    let d = cur % 8;
                    next += d*mult;
                    mult*=10;
                    cur/=8;
                }
                D5Calc { n: next }
            }
        }
    }
    pub fn parse(s: &str) -> Ops {
        let s = s.strip_prefix("[").unwrap().strip_suffix("]").unwrap();
        if s == "oct" {
            Ops::Oct
        } else if s == "bksp" {
            Ops::Bksp
        } else if s.starts_with("*") {
            let n = s[1..].parse::<i32>().unwrap();
            Ops::Mul(n)
        } else if s.starts_with("/") {
            let n = s[1..].parse::<i32>().unwrap();
            Ops::Div(n)
        } else if s.contains("->") {
            let mut parts = s.split("->");
            let a = parts.next().unwrap().parse::<i32>().unwrap();
            let b = parts.next().unwrap().parse::<i32>().unwrap();
            Ops::Repl(a, b)
        } else {
            let n = s.parse::<i32>().unwrap();
            Ops::Num(n)
        }
    }
}

pub fn d5a(input: Vec<String>) -> String {
    let input: Vec<_> = input[0].split(' ').map(D5Calc::parse).collect();
    // println!("{input:?}");

    fn dfs(input: &[Ops], n: i32, cur: D5Calc, res: &mut HashSet<i32>) {
        res.insert(cur.n);
        if n < 3 {
            for i in input {
                dfs(input, n+1, cur.apply(i), res)
            }
        }
    }

    let mut res = HashSet::new();
    dfs(&input, 0, D5Calc::new(), &mut res);
    res.iter().sum::<i32>().to_string()
    // 16068 too low.
}

pub fn d5b(input: Vec<String>) -> String {
    let input: Vec<_> = input[0].split(' ').map(D5Calc::parse).collect();
    // println!("{input:?}");

    fn dfs(input: &[Ops], n: i32, cur: D5Calc, res: &mut HashSet<i32>) {
        if res.contains(&cur.n) { return; }
        res.insert(cur.n);
        // if n < input.len() as i32 {
            let orig = cur;
            for i in input {
                let mut next = cur.apply(i);
                if next.n > 9999 {
                    next = orig;
                }
                dfs(input, n+1, next, res)
            }
        // }
    }

    let mut res = HashSet::new();
    dfs(&input, 0, D5Calc::new(), &mut res);
    res.iter().sum::<i32>().to_string()
    // 16068 too low.
}

fn d6(input: Vec<String>) -> Vec<Vec<usize>> {
    let edges: HashMap<_, _> = input.into_iter().map(|v| {
        let mut v = v.split('-');
        let from = v.next().unwrap().parse::<usize>().unwrap();
        let tos = v.next().unwrap();
        let tos: Vec<_> = tos.split(',').map(|s|s.parse::<usize>().unwrap()).collect();
        (from, tos)
    }).collect();

    let mut adjs = edges.clone();
    for (from, tos) in edges {
        for to in tos {
            adjs.entry(to).or_default().push(from);
        }
    }
    let mut adjs_by_edge_count: HashMap<usize, HashSet<usize>> = adjs.iter().fold(HashMap::new(), |mut h, (f, tos)| {
        h.entry(tos.len()).or_default().insert(*f);
        h
    });

    let n = (adjs.len() as f32).sqrt() as usize;
    assert!(n*n == adjs.len());

    let mut grid = vec![vec![0usize; n]; n];
    // println!("{adjs:?} {} {} {:?}", (adjs.len() as f32).sqrt(), adjs.len(), grid);
    // println!("{:?}", adjsByEdgeCount);
    
    fn dfs(adjs: &HashMap<usize, Vec<usize>>, grid: &mut Vec<Vec<usize>>, y: usize, x: usize, adjs_by_edge_count: &HashMap<usize, HashSet<usize>>, used: &mut HashSet<usize>) -> bool {
        if y >=grid.len() {
            // println!("found {grid:?}");
            return true;
        }
        let is_corner = (y==0 && x==0) || (y==0 && x==grid.len()-1) ||
            (y==grid.len()-1 && x==0) || (y==grid.len()-1 && x==grid.len()-1);
        let is_border = (y==0) || (y==grid.len()-1) || (x==0) || (x==grid.len()-1);

        let candidates = if is_corner {
            adjs_by_edge_count.get(&2) }
        else if is_border {
            adjs_by_edge_count.get(&3) }
        else { 
            adjs_by_edge_count.get(&4) }.unwrap();

        assert!(!candidates.is_empty());

        for c in candidates {
            if !used.contains(c) {
                let allowed_adjs = adjs.get(&c).unwrap();

                // check left & up
                if x>0 && !allowed_adjs.contains(&grid[y][x-1]) {continue;}
                if y>0 && !allowed_adjs.contains(&grid[y-1][x]) {continue;}

                grid[y][x]=*c;
                used.insert(*c);
                let mut nx = x + 1;
                let ny = if nx>=grid.len() { nx=0; y+1} else {y};
                let res = dfs(adjs, grid, ny, nx, adjs_by_edge_count, used);
                if res { return true;}
                grid[y][x]=0;
                used.remove(c);
            }
        }
        false
    }
    dfs(&adjs, &mut grid, 0, 0, &mut adjs_by_edge_count, &mut HashSet::new());
    return grid
    // println!("{n:?} {grid:?}");
}

pub fn d6a(input: Vec<String>) -> String {
    let grid = d6(input);
    let n = grid.len();
    grid[n/2][n/2].to_string()
}

pub fn d6b(input: Vec<String>) -> String {
    let grid = d6(input);
    let n = grid.len();
    // println!("{grid:?}");

    let tofind = if n < 10 { // sample
        HashMap::from([
            (1, (11,20)),
            (2, (10,22)),
            (3, (12,20)),
            (7, (-1,-1)),
    ])} else {
        HashMap::from([
            (1, (47,30)),
            (2, (29,59)),
            (3, (56,35)),
            (2026, (-1,-1)),
    ])};
    let coords: HashMap<_, _> = grid.iter().enumerate().flat_map(|(y,row)| {
        row.iter().enumerate().filter_map(|(x, cell)| {
            tofind.contains_key(cell).then_some((*cell, (y, x)))
        }).collect::<Vec<_>>()
    }).collect();
    
    let mut coords: Vec<_> = coords.into_iter().collect();

    fn ismatch(tofind: &HashMap<usize, (i32, i32)>, coords: &Vec<(usize, (usize, usize))>) -> Option<(i32, i32)> {
        let mut coords: Vec<_, _> = coords.clone();
        for _ in 0..4 {
            let coordsdiff:HashSet<_> = coords.iter().filter_map(|(light, (y,x))| {
                let (newy, newx) = tofind.get(light).unwrap();
                if *newy == -1 { None } else {
                    Some((*newy as i32-*y as i32, *newx as i32-*x as i32))}
            }).collect();
            // println!("{coords:?} {coordsdiff:?}");
            if coordsdiff.len() == 1 {
                return Some(coordsdiff.into_iter().next().unwrap());
            }
            let first = coords.remove(0);
            coords.push(first);
        }
        None
    }

    fn rotate(coords: Vec<(usize, (usize, usize))>, n: usize) -> Vec<(usize, (usize, usize))> {
        coords.iter().map(|(id, (y,x))| {
            let newy = *x;
            let newx = n as i32 - *y as i32 - 1;
            (*id, (newy as usize, newx as usize))
        }).collect()
    }
    fn flip(coords: Vec<(usize, (usize, usize))>, n: usize) -> Vec<(usize, (usize, usize))> {
        coords.iter().map(|(id, (y,x))| {
            let newx = n - x - 1;
            (*id, (*y, newx))
        }).collect()
    }

    let mut ans = None;
    'outer: for _ in 0..2 { // flip
        for _ in 0..4 {  // rotate
            ans = ismatch(&tofind, &coords);
            if ans.is_some() {
                break 'outer
            }
            coords = rotate(coords, n);
        }
        coords = flip(coords, n);
    }

    // println!("{ans:?} {coords:?}");
    let idtofind = coords.into_iter().filter(|(id,_)| {*id == 7 || *id == 2026}).collect::<Vec<_>>();
    let idtofind = idtofind.first().unwrap();
    let y = (idtofind.1.0 + ans.unwrap().0 as usize, idtofind.1.1 + ans.unwrap().1 as usize);
    format!("{y:?}")
}

#[derive(Debug)]
enum D7Inst {
    IsAt(i32, i32),
    IsFrom(i32, i32, String),
    IsBetween(String, String),
}

fn d7solve(graph: &HashMap<String, Vec<D7Inst>>, equals: &HashMap<String, String>, vals: &mut HashMap<String, (i32, i32)>, id: &str) -> (i32, i32) {
    let mut ans = (-1,-1);
    if let Some(v) = vals.get(id) {
        return v.clone();
    }
    let eq = equals.get(id);
    if let Some(eqid) = eq && let Some(&v) = vals.get(eqid) {
        vals.insert(String::from(eqid), v.clone());
        return v.clone();
    }
    
    // handle id is not in graph key, ie. isfrom & isbetween
    for g in graph {
        for i in g.1 {
            match i {
                D7Inst::IsFrom(dy, dx, from) => {
                    if from == id && vals.get(g.0).is_some() {
                        let myval = vals.get(g.0).unwrap();
                        ans = (myval.0 - dy, myval.1 - dx);
                        vals.insert(String::from(id), ans);
                        if let Some(eqid) = eq {
                            vals.insert(String::from(eqid), ans);
                        }
                    }
                },
                D7Inst::IsBetween(from, to) => {
                    if (from == id || to == id) && let Some(myval) = vals.get(g.0) {
                        let otherid = if from == id { to } else { from };
                        if let Some(otherval) = vals.get(otherid) && vals.get(id).is_none() {
                            let dy = myval.0 - otherval.0;
                            let dx = myval.1 - otherval.1;
                            ans = (myval.0 + dy, myval.1 + dx);
                            vals.insert(String::from(id), ans);
                            if let Some(eqid) = eq {
                                vals.insert(String::from(eqid), ans);
                            }
                        }
                    }
                    
                },
                _ => {}
            }
        }
    }
    if ans != (-1,-1) {
        return ans;
    }


    if let Some(insts) = graph.get(id) {
        // println!("{id:?} {insts:?}");
        for ins in insts {
            match ins {
                D7Inst::IsAt(y, x) => { 
                    //  vals inserted at parse time already
                    ans = (*y, *x)
                },
                D7Inst::IsFrom(dy, dx, from) =>  {
                    if let Some(myval) = vals.get(id) && vals.get(from).is_none() {
                        ans = myval.clone();
                        println!("{insts:?}\n{id:?} from {from:?} --> {from:?} = {:?}", (myval.0 - dy, myval.1 - dx));
                        vals.insert(String::from(from), (myval.0 - dy, myval.1 - dx));
                        if let Some(eqid) = eq {
                            vals.insert(String::from(eqid), ans);
                        }
                    } else if vals.get(id).is_none() {
                        let fromval = d7solve(graph, equals, vals, from);
                        if fromval.0 != -1 {
                            ans = (fromval.0 + dy, fromval.1 + dx);
                            vals.insert(String::from(id), ans);
                            if let Some(eqid) = eq {
                                vals.insert(String::from(eqid), ans);
                            }
                            // println!("{insts:?}\n{id:?} from {from:?} --> {id:?} = {ans:?}");
                        }
                    }
                },
                D7Inst::IsBetween(from, to) => {
                    if let Some(myval) = vals.get(id) {
                        if let Some(vala) = vals.get(from) && vals.get(to).is_none() {
                            let dy = myval.0 - vala.0;
                            let dx = myval.1 - vala.1;
                            ans = (myval.0 + dy, myval.1 + dx);

                            vals.insert(String::from(to), ans);
                            if let Some(eqid) = eq {
                                vals.insert(String::from(eqid), ans);
                            }

                            // println!("{id:?} between {from:?} {to:?} ---> {to:?} = {ans:?}");
                        }
                        else if let Some(valb) = vals.get(to) && vals.get(from).is_none() {
                            let dy = myval.0 - valb.0;
                            let dx = myval.1 - valb.1;
                            let ans = (myval.0 + dy, myval.1 + dx);
                            vals.insert(String::from(from), ans);
                            if let Some(eqid) = eq {
                                vals.insert(String::from(eqid), ans);
                            }
                            // println!("{id:?} between {from:?} {to:?} ---> {from:?} = {ans:?}");
                        }
                    }
                    else {
                        let fromval = d7solve(graph, equals, vals, from);
                        let toval = d7solve(graph, equals, vals, to);
                        if fromval.0 != -1 && toval.0 != -1 {
                            ans = ((fromval.0+toval.0)/2, (fromval.1+toval.1)/2);
                            vals.insert(String::from(id), ans);
                            if let Some(eqid) = eq {
                                vals.insert(String::from(eqid), ans);
                            }
                            // println!("{id:?} between {from:?} {to:?} ---> {id:?} = {ans:?}");       
                        }
                    }
                }
            }
        }
    }
    ans
}

fn d7parse(input: Vec<String>) -> (HashMap<String, Vec<D7Inst>>, HashMap<String, (i32, i32)>) {
    let isat = Regex::new(r"^(?<id>\w+) is at (?<y>\d+),(?<x>\d+)").unwrap();
    let isfrom = Regex::new(r"^(?<id>\w+) is (?<dy>[-+]\d+),(?<dx>[-+]\d+) from (?<idfrom>\w+)").unwrap();
    let isbetween = Regex::new(r"^(?<id>\w+) is between (?<ida>\w+) and (?<idb>\w+)").unwrap();

    let mut ans: HashMap<String, Vec<D7Inst>> = HashMap::new();
    let mut vals: HashMap<String, (i32, i32)> = HashMap::new();
    for i in input {
        let (id, ins) = if let Some(c1) = isat.captures(&i) {
            let y = c1["id"].to_owned();
            let dy = c1["y"].parse::<i32>().unwrap();
            let dx = c1["x"].parse::<i32>().unwrap();
            let ins = vals.insert(y.clone(), (dy,dx));
            assert!(ins.is_none());
            (y, D7Inst::IsAt(dy, dx))
        } else if let Some(c) = isfrom.captures(&i) {
            let idto = c["id"].to_owned();
            let dy = c["dy"].parse::<i32>().unwrap();
            let dx = c["dx"].parse::<i32>().unwrap();
            let idfrom = c["idfrom"].to_owned();
            (idto, D7Inst::IsFrom(dy, dx, idfrom))
        } else if let Some(c) = isbetween.captures(&i) {
            let idto = c["id"].to_owned();
            let ida = c["ida"].to_owned();
            let idb = c["idb"].to_owned();
            (idto, D7Inst::IsBetween(ida, idb))
        } else {
            unreachable!()
        };
        ans.entry(id).or_default().push(ins);
    }
    (ans, vals)
}

pub fn d7a(input: Vec<String>) -> String {
    let (graph, mut vals) = d7parse(input);
    let ans = d7solve(&graph, &HashMap::new(), &mut vals, &"SHOVEL".to_string());
    format!("{ans:?}")
}

pub fn d7b(input: Vec<String>) -> String {
    let (graph, mut vals) = d7parse(input);
    
    let isequalsame = || -> HashMap<String, String> {
        let mut ans = HashMap::new();
        for (id, insts) in &graph {
            let mut betweens = vec![];
            for i in insts {
                match i {
                    D7Inst::IsBetween(a, b) => {
                        let mut a = [a.clone(), b.clone()];
                        a.sort_unstable();
                        betweens.push(a);
                    },
                    _ => {}
                }
            }
            if betweens.len()>=2 {
                betweens.sort_unstable();
                let mut prev = &betweens[0];
                for b in &betweens[1..] {
                    if prev[0] == b[0] {
                        ans.insert(prev[1].clone(), b[1].clone());
                        ans.insert(b[1].clone(), prev[1].clone());
                    } else if prev[1] == b[1] {
                        ans.insert(prev[0].clone(), b[0].clone());
                        ans.insert(b[0].clone(), prev[0].clone());
                    }
                }
            }
        }
        ans
    };
    let equals = isequalsame();
    println!("equals: {:?}", equals);

    // fn cnt_edges(graph: &HashMap<String, D7Inst>) -> HashMap<&str, Vec<&str>> {
    //     let mut inedges: HashMap<&str, Vec<&str>> = HashMap::new();
    //     for (id, inst) in graph {
    //         match inst {
    //             D7Inst::IsAt(_, _) => {
    //                 inedges.entry(id).or_default();
    //             },
    //             D7Inst::IsBetween(a, b) =>
    //                 inedges.entry(id ).or_default().append(&mut vec![a,b]),
    //             D7Inst::IsFrom(_, _, idfrom) =>
    //                 inedges.entry(id).or_default().push(idfrom)
    //         }
    //     }
    //     inedges
    // }
    while vals.get("X").is_none() {
        println!("loop known:{} total:{}", vals.len(), graph.len());
        for k in &graph {
            for i in &graph[k.0] {
                match i {
                    D7Inst::IsBetween(from, to) => {
                        d7solve(&graph, &equals, &mut vals, from);
                        d7solve(&graph, &equals, &mut vals, to);
                    },
                    D7Inst::IsFrom(_, _, from) => {
                        d7solve(&graph, &equals, &mut vals, from);
                    },
                    _ => {}
                }
            }
            d7solve(&graph, &equals, &mut vals, k.0);
        }
        println!("X: {:?}", vals.get("X"));
        println!("unsolved: {:?}", graph.keys().filter(|k| vals.get(*k).is_none()).collect::<Vec<_>>());
    }
    format!("{:?}", vals.get("X").unwrap())
}
 
pub fn d8a(input: Vec<String>) -> String {
    let seed = input[0].split(": ").nth(1).unwrap().as_bytes();
    let start = input[1].split(": ").nth(1).unwrap().parse::<usize>().unwrap();
    let len = input[2].split(": ").nth(1).unwrap().parse::<usize>().unwrap();

    let mut map:Vec<_> = (0..seed.len()).collect();
    let mut ans = vec![];
    ans.reserve((start+len) as usize);
    let mut step = 1;
    while map.len() < start+len {
        for s in (0..step).rev() {
            let p = map[step+s-1];
            map.push(p);
            if map.len()>=start && ans.len()< len {
                ans.push(seed[p] as char);
            }
            if ans.len()>=len { break; }
        }
        step+=1;
    }
    println!("{map:?}");
    ans.into_iter().collect()
}


pub fn d8b(input: Vec<String>) -> String {
    /*
seed:             0-4
step 0: 0         5     =>>  0
step 1: rev 1-2   6-7   =>>  2 -1
step 2: rev 2-4   8-10  =>>  4 -3 -2
step 3: rev 3-6   11-14 =>>  6 -5 -4 -3          ==> 2-0- 4-3
step 4: rev 4-8   15-19 =>>  8 -7 -6 -5 -4       ==> 4- 1-2 -0- 4
step 5: rev 5-10  20-25 =>> 10 -9 -8 -7 -6 -5    ==> 2-3-4 -  1-2  0
step 6: rev 6-12  26-32 =>> 12-11-10 -9 -8 -7 -6 
abcdeacbedccaedebcaecdebca
    */
    let seed = input[0].split(": ").nth(1).unwrap().as_bytes();
    let start = input[1].split(": ").nth(1).unwrap().parse::<usize>().unwrap() - 1 + 100_000_000_000_000;
    let len = input[2].split(": ").nth(1).unwrap().parse::<usize>().unwrap();
    println!("{seed:?} {start} {len}");
    let mut map = vec![];
    let mut pos = seed.len();
    let mut step = 0;
    while pos < start+len {
        map.push((pos, 2*step, step+1));  // target, src, length
        pos+=step+1;
        step+=1;
    }
    // println!("{:?}", map);
    let mut ans: Vec<_> = (start..start+len).collect();

    fn reduce(pos: &mut [usize], map: &[(usize, usize,  usize)], seedlen: usize) -> bool {
        let mut can_reduce = false;
        for p in pos {        
            let mapi = map.partition_point(|x| x.0+x.2 -1 < *p);
            // println!("{} -> {:?}", *p, map[mapi]);
            let (target, mut src, targetlen) = map[mapi];
            for targetpos in target..target+targetlen {
                if targetpos == *p {
                    *p = src;
                    if src >= seedlen {
                        can_reduce = true;
                    }
                    // println!("{targetpos} {src}");
                }
                src = src.saturating_sub(1);
            }
        }
        can_reduce
    }
    while reduce(&mut ans, &map, seed.len()) {
        println!("{ans:?}");
    };
    ans.into_iter().map(|a|seed[a] as char).collect()
}



type D9Neighbours = (HashSet<char>, HashSet<char>, HashSet<char>, HashSet<char>); // up, right, down, left
fn d9possibilities() -> HashMap<char, D9Neighbours> {
    return HashMap::from([
        ('#', (HashSet::from(['-', 'L', 'J']), HashSet::from(['|', 'F', 'L']), HashSet::from(['-', 'F', '7']), HashSet::from(['|', '7', 'J']))),
        ('|', (HashSet::from(['|', 'F', '7']), HashSet::from(['|', 'F', 'L']), HashSet::from(['|', 'L', 'J']), HashSet::from(['|', '7', 'J']))),
        ('-', (HashSet::from(['-', 'L', 'J']), HashSet::from(['-', '7', 'J']), HashSet::from(['-', 'F', '7']), HashSet::from(['-', 'F', 'L']))),
        ('F', (HashSet::from(['-', 'L', 'J']), HashSet::from(['-', '7', 'J']), HashSet::from(['|', 'L', 'J']), HashSet::from(['|', '7', 'J']))),
        ('7', (HashSet::from(['-', 'L', 'J']), HashSet::from(['|', 'F', 'L']), HashSet::from(['|', 'L', 'J']), HashSet::from(['-', 'F', 'L']))),
        ('L', (HashSet::from(['|', 'F', '7']), HashSet::from(['-', '7', 'J']), HashSet::from(['-', 'F', '7']), HashSet::from(['|', '7', 'J']))),
        ('J', (HashSet::from(['|', 'F', '7']), HashSet::from(['|', 'F', 'L']), HashSet::from(['-', 'F', '7']), HashSet::from(['-', 'F', 'L']))),
    ]);
}

fn d9deduce(grid: &mut [Vec<char>], canbe: &HashMap<char, D9Neighbours>, around: Option<(usize, usize)>) -> (Vec<Vec<Option<HashSet<char>>>>, usize, usize, usize, usize) {
    let h = grid.len();
    let w = grid[0].len();
    let (mut cells, y1, x1, y2, x2) = if let Some((aroundy, aroundx)) = around {
        let y1 = aroundy.saturating_sub(2);
        let y2 = aroundy.saturating_add(2).min(h-1);
        let x1 = aroundx.saturating_sub(2);
        let x2 = aroundx.saturating_add(2).min(w-1);
        let cells: Vec<Vec<Option<HashSet<char>>>> = vec![vec![None; 5]; 5];
        (cells, y1, x1, y2, x2)
    } else {
        let cells:Vec<Vec<Option<HashSet<char>>>> = vec![vec![None; w]; h];
        (cells, 0, 0, h-1, w-1)
    };
    // println!("dedude border {y1},{x1} {y2},{x2}");
    if y1 == 0 {
        for x in x1..=x2 {
            if x == 0 {
                cells[y1-y1][x-x1] = Some(HashSet::from(['F']));
            }
            else if x == w-1 {
                cells[y1-y1][x-x1] = Some(HashSet::from(['7']));
            } else {
                cells[y1-y1][x-x1] = Some(HashSet::from(['-', 'F', '7']));
            }
        }
    }
    if y2 == h - 1 {
        for x in x1..=x2 {
            if x == 0 {
                cells[y2-y1][x-x1] = Some(HashSet::from(['L']));
            }
            else if x == w-1 {
                cells[y2-y1][x-x1] = Some(HashSet::from(['J']));
            } else {
                cells[y2-y1][x-x1] = Some(HashSet::from(['-', 'L', 'J']));
            }
        }
    }
    for y in y1..=y2 {
        if x1==0 && cells[y-y1][x1-x1].is_none() {
            cells[y-y1][0] = Some(HashSet::from(['|', 'F', 'L']));
        }
        if x2==w-1 && cells[y-y1][x2-x1].is_none() {
            cells[y-y1][w-1-x1] = Some(HashSet::from(['|', '7', 'J']));
        }
    }
    // println!("border {y1},{x1} {y2},{x2} {cells:?}");

    for y in y1..=y2 {
        for x in x1..=x2 {
            let cell = grid[y][x];
            if let Some((up, right, down, left)) = canbe.get(&cell) {
                // println!("fill {y} {x} {cell}");
                if y>0 && y-1>=y1 {
                    cells[y-1-y1][x-x1] = cells[y-1-y1][x-x1].as_mut().and_then(|c|
                        Some(c.intersection(up).copied().collect())
                    ).or_else(|| Some(up.clone()));
                }
                if y+1<=y2 {
                    cells[y+1-y1][x-x1] = cells[y+1-y1][x-x1].as_mut().and_then(|c|
                        Some(c.intersection(down).copied().collect())
                    ).or_else(|| Some(down.clone()));
                }
                if x>0 && x-1>=x1 {
                    cells[y-y1][x-1-x1] = cells[y-y1][x-1-x1].as_mut().and_then(|c|
                        Some(c.intersection(left).copied().collect())
                    ).or_else(|| Some(left.clone()));
                }
                if x+1<=x2 {
                    cells[y-y1][x+1-x1] = cells[y-y1][x+1-x1].as_mut().and_then(|c|
                        Some(c.intersection(right).copied().collect())
                    ).or_else(|| Some(right.clone()));
                }
            }
        }
    }
    (cells, y1, x1, y2, x2)
}

fn d9solve(input: Vec<String>) -> Vec<Vec<char>> {
    let mut grid = vs2vvc(input);
    let canbe = d9possibilities();
    
    fn deduceandfill(grid: &mut [Vec<char>], canbe: &HashMap<char, D9Neighbours>) -> i64 {
        let (cells, _, _, _, _) = d9deduce(grid, canbe, None);
        // println!("deduce {cells:?}");
        let mut changed = 0;
        for (y,row) in grid.iter_mut().enumerate() {
            for (x, cell) in row.iter_mut().enumerate() {
                if let Some(c1) = &cells[y][x] {
                    if c1.len()==1 {
                        let repl =  c1.iter().next().unwrap();
                        if *cell=='.' {
                            *cell = *repl;
                            changed+=1;
                            // println!("{y} {x} {cell} {} {c}", (1+y as i64+(x as i64)*1000) * cost.get(cell).unwrap());
                        }
                    }
                }
            }
        }
        // println!("{}", vvc2str(&grid));
        changed
    }

    // println!("{}", vvc2str(&grid));
    while deduceandfill(&mut grid, &canbe)>0 {};
    grid
}

fn d9cost(grid: &[Vec<char>]) -> i64 {
    let cost = HashMap::from([
        ('|', 2i64),
        ('-', 3),
        ('F', 5),
        ('7', 7),
        ('L', 11),
        ('J', 13)]);
    let mut c = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            if let Some(tile_cost) = cost.get(cell) {
                c += (1 + y as i64 + (x as i64) * 1000) * tile_cost;
            }
        }
    }
    c
}

pub fn d9a(input: Vec<String>) -> String {
    let grid = d9solve(input);
    // println!("{}", vvc2str(&grid));
    d9cost(&grid).to_string()
}


pub fn d9b(input: Vec<String>) -> String {
    let mut grid = d9solve(input);
    println!("deduced\n{}", vvc2str(&grid));   
    let canbe = d9possibilities();

    let canmove = HashMap::from([
        ('-', vec!([0,-1], [0,1])),
        ('|', vec!([1,0], [-1,0])),
        ('F', vec!([1,0], [0,1])),
        ('7', vec!([1,0], [0,-1])),
        ('L', vec!([-1,0], [0,1])),
        ('J', vec!([-1,0], [0,-1])),
    ]);

    fn dfs(l: i32, grid: &mut [Vec<char>], y:usize, x:usize, canbe: &HashMap<char, D9Neighbours>, visited: &mut HashSet<(usize, usize)>, canmove: &HashMap<char, Vec<[i32;2]>>, tovisit: usize) -> bool {
        println!("{l} ---> {y} {x}\n{}", "-");//vvc2str(grid));
        if visited.len() == tovisit {
            return true
        }
        let (nexts, y1, x1, y2, x2) = d9deduce(grid, canbe, Some((y, x)));
        if let Some(canmoves) = canmove.get(&grid[y][x]) {
            for [dy,dx] in canmoves {
                let (ny, nx) = (y as i32+dy, x as i32+dx);
                if ny>=0 && ny < grid.len() as i32 && nx>=0 && nx<grid[0].len() as i32 {
                    let ny = ny as usize;
                    let nx = nx as usize;
                    // println!("{ny},{nx} {y1},{x1} {y2},{x2} {:?}", nexts);
                    if !visited.contains(&(ny, nx)) && let Some(next) = &nexts[ny-y1][nx-x1] {
                        visited.insert((ny, nx));
                        for n in next {
                            let save = grid[ny][nx];
                            if save == '.' {
                                grid[ny][nx] = *n;
                            } else if save == '#' {
                                continue;
                            } else if save != *n {
                                continue;
                            }
                            if dfs(l+1, grid, ny, nx, canbe, visited, canmove, tovisit) {
                                return true
                            }
                            grid[ny][nx] = save;
                        }
                        visited.remove(&(ny, nx));
                    }
                }
            }
        }

        false
    }

    let mut tovisit = 0;
    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x]!='#' {tovisit+=1}
        }
    }

    for y in 0..grid.len() {
        for x in 0..grid[0].len() {
            if grid[y][x]!='#' {
                let mut visited = HashSet::new();
                visited.insert((y,x));
                dfs(0, &mut grid, y, x, &canbe, &mut visited, &canmove, tovisit);
                break;
            }
        }
    }
    println!("finish\n{}", vvc2str(&grid));
    d9cost(&grid).to_string()
}


fn d10parse(input: Vec<String>) -> Vec<Vec<Vec<char>>> {
    let mut ans = vec![];
    let mut grid = vec![];
    for line in vs2vvc(input) {
        if line.is_empty() {
            ans.push(std::mem::take(&mut grid));
        } else {
            grid.push(line);
        }
    }
    if !grid.is_empty() {
        ans.push(grid);
    }
    ans
}

pub fn d10a(input: Vec<String>) -> String {
    let input = d10parse(input);
    fn solve(grid: &[Vec<char>]) -> Vec<Vec<i64>> {
        let h = grid.len();
        let w = grid[0].len();

        let robots = vvc_find(grid, '@');
        let solve1 = |&(y, x)| {
            let mut q = VecDeque::new();
            q.push_back((y,x,0));
            let mut ans = vec![];
            let mut visited = HashSet::new();

            while let Some((y,x, d)) = q.pop_front() {
                visited.insert((y,x));
                for (dy,dx) in [(0,1), (0,-1), (-1,0), (1,0)] {
                    let ny = y as i32 + dy;
                    let nx = x as i32 + dx;
                    if ny>=0 && ny<h as i32 && nx>=0 && nx < w as i32 {
                        let ny = ny as usize;
                        let nx = nx as usize;
                        if grid[ny][nx]!='#' && !visited.contains(&(ny, nx)) {
                            visited.insert((ny, nx));
                            if grid[ny][nx]=='S' {
                                ans.push(d+1);
                            } else {
                                q.push_back((ny, nx, d+1));
                            }
                        }
                    }
                }
            }
            ans
        };

        let dists: Vec<_> = robots.iter().map(solve1).collect();
        // println!("{} {:?}", vvc2str(grid), dists);
        dists
    }

    let mut ans = 1;
    for i in input {
        // println!("\n\n-{}-", vvc2str(&i));
        ans *= solve(&i).iter().flatten().sum::<i64>();
    }
    ans.to_string()
}

pub fn d10b(input: Vec<String>) -> String {
    let input = d10parse(input);

    #[derive(Clone, Debug)]
    struct State {
        y: usize,
        x: usize,
    }
    
    #[derive(Debug)]
    struct TurnState {
        d: usize,
        states: Vec<State>,
    }

    fn solve(grid: &[Vec<char>]) -> i64 {
        let robots = vvc_find(grid, '@');

        let mut q = VecDeque::new();
        let initial = TurnState {
            d: 0,
            states: robots.iter().map(|r| State {
                y: r.0, x: r.1}).collect(),
            
        };
        q.push_back(initial);

        fn trymove<'a>(grid: &[Vec<char>], t: &'a State, dy: i32, dx: i32) -> (usize, usize, &'a State) {
            let ny = t.y as i32 + dy;
            let nx = t.x as i32 + dx;
            let ny = ny as usize;
            let nx = nx as usize;
            if grid[ny][nx]=='#' {
                (t.y,t.x,t)
            }
            else {
                (ny,nx, t)
            }
        }

        let next1 = |ts: &[State]| -> Vec<Vec<State>> {
            let mut nextpos: Vec<Vec<State>> = vec![];
            for &(dy,dx) in [(0,1), (0,-1), (-1,0), (1,0)].iter() {
                let ns: Vec<_> = ts.iter().map(|t| trymove(grid,t, dy, dx)).collect();
                let mut nextposthisdir: Vec<State> = vec![];
                for (ny, nx, t) in ns {
                    let ns = State {
                        y: ny,
                        x: nx,
                    };
                    nextposthisdir.push(ns);
                }
                nextpos.push(nextposthisdir);
            }
            nextpos
        };

        let mut visited = HashSet::from([robots.iter().map(|r| (r.0, r.1)).collect()]);

        let mut i = 0;
        while let Some(turn) = q.pop_front() {
            let nextpos = next1(&turn.states);
            i+= 1;
            if i%100000 == 0 {
                println!("{turn:?} {}", q.len());
            }
            for np in nextpos {
                let nextposyx: Vec<_> = np.iter().map(|np|(np.y, np.x)).collect();
                if !visited.contains(&nextposyx) {
                    // println!("     => {np:?}");

                    let all_finished = np.iter().all(|n|grid[n.y][n.x]=='S');
                    if all_finished {println!("{}",turn.d+1); return turn.d as i64+1}

                    visited.insert(nextposyx);
                    q.push_back(TurnState { d: turn.d + 1, states: np});
                }
            }
            // println!("{}, {}", turn[0].d, q.len());
        }
        unreachable!()
    }

    let mut ans = 1;
    for i in input {
        println!("\n\n{}-", vvc2str(&i));
        ans *= solve(&i);
    }
    ans.to_string()
}

#[derive(Debug)]
enum D11Inst {
    Plus(i64, Option<(i64, fn(&i64, &i64) -> bool)>),
    Sub(i64, Option<(i64, fn(&i64, &i64) -> bool)>),
}

fn d11parse(input: Vec<String>) -> Vec<D11Inst> {
    let re = Regex::new(r"acc = (?<lhs>[-\w]+) (?<op>[-+]) (?<rhs>[-\w]+)(\sif acc (?<if>[<>]) (?<ifop>[-\d]+))?").unwrap();
    input.into_iter().map(|i| {
        let i = re.captures(&i).unwrap();
        // println!("{} {} {} {} {}", &i["op"], &i["lhs"], &i["rhs"]);
        let cond = i.name("if").map(|ifop| {
            (i["ifop"].parse::<i64>().unwrap(), 
                if &i["if"]==">" { i64::ge } else {i64::le})
        });
        if &i["op"] == "+" {
            D11Inst::Plus(i["rhs"].parse::<i64>().unwrap(), cond)
        }
        else {
            D11Inst::Sub(i["lhs"].parse::<i64>().unwrap(), cond)
        }
    }).collect()
}

pub fn d11a(input: Vec<String>) -> String {
    let input = d11parse(input);

    fn evalcond(acc: &i64, cond: Option<(i64, fn(&i64, &i64) -> bool)>) -> bool {
        cond.map_or(true, |cond| {
            cond.1(acc, &cond.0)
        })
    }

    let mut acc = 2026;
    for i in input {
        acc = match i {
            D11Inst::Plus(rhs, cond) => {
                if evalcond(&acc, cond) {
                    acc + rhs
                } else {
                    acc
                }
            },
            D11Inst::Sub(rhs, cond) => {
                if evalcond(&acc, cond) {
                    rhs - acc
                } else {
                    acc
                }
            }
        };
        // println!("{i:?} {acc:?}");
    }

    // 6170980581405 too high

    acc.to_string()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_d9s() {
        for (file, expected) in [
            ("d9s1.txt", "290521"),
            ("d9s2.txt", "50104"),
            ("d9s3.txt", "1853455"),
        ] {
            let input = read(format!("src/{file}"));
            assert_eq!(d9a(input), expected, "failed for {file}");
        }
    }


}