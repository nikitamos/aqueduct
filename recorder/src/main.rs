use aqueduct::{flowchart, recorder::FlowchartRecorder};

fn main() {
    let f = flowchart!(
        @ "Start"
        / "Input user name"
        = "Capitalize user name"
        / "Output 'Hello, {username}!'"
        @ "End"
    );
    dbg!(f);
}
