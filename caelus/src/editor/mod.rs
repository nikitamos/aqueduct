use std::rc::Rc;

use aqueduct::{UnitConfig, nodes::Node, rendering::render};
use leptos::{
    html::{Div, Textarea},
    prelude::*,
};

use crate::render::{FlowchartState, SvgDomRenderer};

mod gap_buffer;

const SAMPLE: &'static str = r#"term "start"
io "x"
do "y"

if "??" {
  do "z"
  io "w"
} else {
  do "8"
}
term "end"
"#;

#[component]
pub fn Editor(
    errors: WriteSignal<String>,
    flowchart: WriteSignal<Option<Rc<Node>>, LocalStorage>
) -> impl IntoView {
    let input_text: NodeRef<Textarea> = NodeRef::new();
    let mut recompute_str = move |source: &str| match fistula::parse_string(source) {
        Ok(ast) => {
            let root = fistula::record_ast(ast).collect_to_node();
            if root.is_none() {
                *errors.write() = "empty flowchart".to_string();
                return;
            }
            *errors.write() = String::new();
            *flowchart.write() = root;
        }
        Err(p) => *errors.write() = p.to_string(),
    };
    // let mut recompute_str2 = recompute_str.clone();
    // let recompute = move |_ev| {
    //     let source = input_text.get().expect("textarea must be mounted").value();
    //     recompute_str2(&source);
    // };

    let (line_count, set_line_count) = signal(SAMPLE.lines().count());

    let update_line_counter = move |_ev| {
        let text = input_text
            .get()
            .expect("text input must be mounted")
            .value();
        *set_line_count.write() = text.lines().count();
        recompute_str(&text);
        // match ev.input_type().as_ref() {
        // "insertLineBreak" | "insertParagraph" => *set_line_count.write() += 1,
        // "insertFromPaste" => {
        //     *set_line_count.write() += ev
        //         .data_transfer()
        //         .and_then(|x| x.get_data("text/plain").ok())
        //         .map_or(0, |t| t.lines().count())
        // },
        // _ => {}
        //}
    };

    view! {
        // <p>Editor <button on:click=recompute>Ready</button></p>

        <div id="editor-container">
            <ol class="line-numbers">
                <For
                    each=move || 0..=line_count.get()
                    key=|x| *x
                    let(line)
                    >
                    <li class="line-number">{line + 1}</li>
                </For>
            </ol>
            <textarea node_ref=input_text on:input=update_line_counter contenteditable=true id="editor-area" spellcheck="false">
            {SAMPLE}
            </textarea>
        </div>
    }
}
