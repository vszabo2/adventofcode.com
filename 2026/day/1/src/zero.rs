fn main() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("input");
    let (mut a1, mut a2, mut a3, mut a4, mut a5, mut a6) = (0, 0, 0, 0, 0, 0);
    let (mut b1, mut b2, mut b3, mut b4, mut b5, mut b6) = (0, 0, 0, 0, 0, 0);
    for line in std::fs::read_to_string(path).expect("failed to read input").lines() {
        let num: u32 = line.parse().expect("failed to parse line");
        if b1 != 0 && num == a1 {
            b1 += 1;
        } else if b2 != 0 && num == a2 {
            b2 += 1;
        } else if b3 != 0 && num == a3 {
            b3 += 1;
        } else if b4 != 0 && num == a4 {
            b4 += 1;
        } else if b5 != 0 && num == a5 {
            b5 += 1;
        } else if b6 != 0 && num == a6 {
            b6 += 1;
        } else if a1 == 0 {
            (a1, b1) = (num, 1);
        } else if a2 == 0 {
            (a2, b2) = (num, 1);
        } else if a3 == 0 {
            (a3, b3) = (num, 1);
        } else if a4 == 0 {
            (a4, b4) = (num, 1);
        } else if a5 == 0 {
            (a5, b5) = (num, 1);
        } else if a6 == 0 {
            (a6, b6) = (num, 1);
        } else {
            println!("more than 6 distinct numbers")
        }
    }
    println!("[({a1}, {b1}), ({a2}, {b2}), ({a3}, {b3}), ({a4}, {b4}), ({a5}, {b5}), ({a6}, {b6})]");
    let result: u32 = [(a1, b1), (a2, b2), (a3, b3), (a4, b4), (a5, b5), (a6, b6)]
        .iter()
        .map(|(the_number, its_count)|
            if [b1, b2, b3, b4, b5, b6].iter().map(|x| if its_count > x {1} else {0}).sum::<u32>() >= 3 {
                *the_number
            } else {
                1
            }
        )
        .product();
    println!("{result}");
    
}
