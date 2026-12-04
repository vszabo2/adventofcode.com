fn main() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("input");
    let grid = std::fs::read(path).expect("failed to read input");
    let grid: Vec<_> = grid
        .split(|c| *c == b'\n')
        .filter(|line| !line.is_empty())
        .collect();
    let l1 = grid.len();
    assert!(l1 > 0);
    let l2 = grid[0].len();
    for line in &grid {
        assert!(line.len() == l2);
    }

    let grid_get = |a, b| {
        let (Ok(i1), Ok(i2)) = (usize::try_from(a), usize::try_from(b)) else {
            return None;
        };
        grid.get(i1).and_then(|row|row.get(i2))
    };

    let mut result = 0;
    for i1 in { 0..l1.try_into().unwrap() } {
        for i2 in { 0..l2.try_into().unwrap() } {
            if *grid_get(i1, i2).unwrap() == b'#' {
                let mut k1 = 1;
                loop {
                    let mut k2 = 0;
                    loop {
                        match (grid_get(i1+k1, i2-k2), grid_get(i1+k2, i2+k1), grid_get(i1 + k1 + k2, i2 + k1 - k2)) {
                            (Some(b'#'), Some(b'#'), Some(b'#')) => result += 1,
                            (Some(_), Some(_), Some(_)) => (),
                            _ => break,
                        };
                        k2 += 1;
                    }
                    if k2 == 0 {
                        break;
                    } else {
                        k1 += 1;
                    }
                }
            }
        }
    }
    println!("{result}");
}
