use aqueduct::rendering::latex::LaTeXRenderer;

fn main() {
    let f = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    match fistula::parser::parse_string(&f) {
        Ok(tree) => {
            let flowchart = fistula::record_ast(tree);
            let mut tex = LaTeXRenderer::open(
                std::fs::OpenOptions::new()
                    .write(true)
                    .create(true)
                    .truncate(true)
                    .open("out.tex")
                    .unwrap(),
            );
            aqueduct::rendering::render(&mut tex, flowchart.collect_to_node().unwrap());
        }
        Err(e) => println!("failed to parse: {e}"),
    }
}
