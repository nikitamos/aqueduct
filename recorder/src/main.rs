use aqueduct::{
    flowchart,
    recorder::FlowchartRecorder,
    rendering::{Arrow, Renderer, latex::LaTeXRenderer, render},
};

fn main() {
    let f = flowchart!(
        @ "Start"
        / "Input user name"
        = "Capitalize user name"
        / "Output 'Hello, {username}!'"
        @ "End"
    );
    // dbg!(f);
    let mut latex = LaTeXRenderer::open(std::fs::File::create("out.tex").unwrap());
    render(&mut latex, f.unwrap().take_root());
}
