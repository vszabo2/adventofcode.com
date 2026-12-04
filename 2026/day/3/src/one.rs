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
    let mut result = 0;
    for i1 in { 0..l1 } {
        for i2 in { 0..l2 } {
            if grid[i1][i2] == b'#' {
                let mut j1 = i1 + 1;
                let mut j2 = i2 + 1;
                while j1 < l1 && j2 < l2 {
                    if grid[i1][j2] == b'#' && grid[j1][i2] == b'#' && grid[j1][j2] == b'#' {
                        result += 1;
                    }
                    j1 += 1;
                    j2 += 1;
                }
            }
        }
    }
    println!("{result}");
}
