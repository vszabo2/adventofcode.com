fn main() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("input");
    let program = std::fs::read_to_string(path).expect("failed to read input");
    let program = program.trim();
    let mut cur = 0;
    let mut result = 0;
    for c in program.chars() {
        let i = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("bad program character"),
        };
        let mut inc = i - cur;
        if inc <= 0 {
            inc += 6;
        }
        cur = i;
        result += inc;
    };
    println!("{result}");
}
