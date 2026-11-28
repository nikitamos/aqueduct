use aqueduct::{
    flowchart,
    rendering::{latex::LaTeXRenderer, render},
};

fn main() {
    let _f = flowchart!(
        @ "Start"
        / "Input user name"
        = "Capitalize user name"
        / "Output 'Hello, {username}!'"
        @ "End"
    );
    let f2 = flowchart!(
        @ "Start"
        if "condition" {
            = "iftrue"
            if "c3" {
                / "y"
            } else {
                / "z"
            }
        } else {
            = "iffalse :)"
            if "condition 2" {
                / "Good bye"
            } else {
                = "Whooops, why are you still here"
                / "И сниде огнь отъ Бога съ небесе"
            }
        }
        @ "End"
    );
    // dbg!(f);
    let mut latex = LaTeXRenderer::open(std::fs::File::create("out.tex").unwrap());
    render(&mut latex, f2.unwrap().take_root());
}
