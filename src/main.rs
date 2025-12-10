fn main() {
    let input = std::env::args_os().nth(1).expect("Missing input file");
    let code = std::fs::read(input).expect("Failed to read input");
    let events = oxipt_syntax::parse(&code);
    println!("{:#?}", events);
}
