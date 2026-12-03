fn main() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("input");
    let mut map = std::collections::HashMap::new();
    for line in std::fs::read_to_string(path).expect("failed to read input").lines() {
        let num: u32 = line.parse().expect("failed to parse line");
        let count = map.entry(num).or_insert(0);
        *count += 1;
    }
    let mut heap = std::collections::BinaryHeap::with_capacity(map.len());
    for (number, count) in map {
        heap.push((std::cmp::Reverse(count), number));
    }
    let result: u32 = (1..=3).into_iter().map(|_| {
        let (_reverse_count, number) = heap.pop().expect("expected at least 3 items");
        number
    }).product();
    println!("{result}");
}
