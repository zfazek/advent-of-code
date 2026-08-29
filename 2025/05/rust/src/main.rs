fn main() {
    let (ranges, ids) = include_str!("../../input.txt").split_once("\n\n").unwrap();
    let mut rs = Vec::new();
    for range in ranges.lines() {
        let (a, b) = range.split_once("-").unwrap();
        let (a, b) = (a.parse::<i64>().unwrap(), b.parse::<i64>().unwrap());
        rs.push((a, b));
    }
    loop {
        let mut idx = 0;
        let mut changed = false;
        let mut new_rs = Vec::new();
        for i in 0..rs.len() {
            let a = rs[i].0;
            let b = rs[i].1;
            for j in i + 1..rs.len() {
                let min = rs[j].0;
                let max = rs[j].1;
                //println!("{:?} {} {} {} {} {:?}", rs, a, b, min, max, new_rs);
                if a >= min && a <= max && b >= max {
                    new_rs.push((min, b));
                    changed = true;
                    idx = j;
                    break;
                } else if a <= min && b <= max && b >= min {
                    new_rs.push((a, max));
                    changed = true;
                    idx = j;
                    break;
                } else if a <= min && b >= max {
                    new_rs.push((a, b));
                    changed = true;
                    idx = j;
                    break;
                } else if a >= min && b <= max {
                    new_rs.push((min, max));
                    changed = true;
                    idx = j;
                    break;
                }
                //println!("{:?}", new_rs);
            }
            if changed {
                for j in i + 1..rs.len() {
                    if j == idx {
                        continue;
                    }
                    new_rs.push(rs[j]);
                }
                break;
            } else {
                new_rs.push((a, b));
                //println!("{:?}", new_rs);
            }
        }
        rs.clear();
        rs.append(&mut new_rs);
        //println!("{}", rs.len());
        //rs = new_rs;
        //println!("{:?}", rs);
        if !changed {
            break;
        }
    }
    //println!("{:?}", rs);
    let result1 = ids
        .lines()
        .map(|id| id.parse::<i64>().unwrap())
        .filter(|id| foo(*id, &rs))
        .count();
    println!("{}", result1);
    let result2 = rs.iter().map(|(min, max)| max - min + 1).sum::<i64>();
    println!("{}", result2);
}

fn foo(id: i64, ranges: &Vec<(i64, i64)>) -> bool {
    ranges.iter().any(|(a, b)| id >= *a && id <= *b)
}
