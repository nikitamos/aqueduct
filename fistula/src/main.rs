fn main() {
    let f = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    match fistula::parser::parse_string(&f) {
        Ok(tree) => println!("{tree:#?}"),
        Err(e) => println!("failed to parse: {e}"),
    }
}
