pub fn examples() -> Vec<(u32, bool, &'static str, u32)> {
    let (_, table) = include_str!("../kb/ENR-CAPACITY.md")
        .split_once("| Available | Accepts waitlist | Result | New confirmations |\n")
        .expect("header ENR-CAPACITY");
    let mut lines = table.lines();
    assert_eq!(lines.next(), Some("| --- | --- | --- | --- |"));
    let rows: Vec<_> = lines
        .take_while(|l| !l.trim().is_empty())
        .map(|l| {
            let parts: Vec<_> = l
                .trim()
                .strip_prefix('|')
                .unwrap()
                .strip_suffix('|')
                .unwrap()
                .split('|')
                .map(str::trim)
                .collect();
            let [available, accepted, result, delta] = parts[..] else {
                panic!("invalid row {l}")
            };
            (
                available.parse().unwrap(),
                match accepted {
                    "Yes" => true,
                    "No" => false,
                    _ => panic!("unknown waitlist choice"),
                },
                result,
                delta.parse().unwrap(),
            )
        })
        .collect();
    assert!(!rows.is_empty());
    rows
}
