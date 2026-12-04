fn main() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("input");
    let program = std::fs::read_to_string(path).expect("failed to read input");
    let program = program.trim();
    let mut counts = [0; 6];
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
        counts[i] += 1;
    };
    let mut result = 0;
    let mut increment = 6;
    for i in [0, 5, 4, 3, 2, 1] {
        let count = counts[i];
        if count == 0 {
            increment -= 1;
        } else {
            result += increment;
            result += 6 * (counts[i] - 1);
            increment = 5;
        }
    }
    println!("{result}");
}
