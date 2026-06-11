use aqueduct::{
    flowchart,
    recorder::FlowchartRecorder,
    rendering::{Renderer, render},
};

struct X;
impl Renderer for X {
    type BlockId = i32;

    fn add_arrow(&mut self, origin: Self::BlockId, destination: Self::BlockId) {}

    fn add_block(
        &mut self,
        location: aqueduct::rendering::Location<Self::BlockId>,
        block: aqueduct::rendering::Block,
    ) -> Self::BlockId {
        println!("Adding {} at ({:?})", block.text, location);
        0
    }
}

fn main() {
    let f = flowchart!(
        @ "Start"
        / "Input user name"
        = "Capitalize user name"
        / "Output 'Hello, {username}!'"
        @ "End"
    );
    // dbg!(f);
    render(&mut X, f.unwrap().take_root());
}
