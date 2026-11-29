use aqueduct::UnitConfig;
use aqueduct::rendering::render;
use caelus::preview::{Preview, PreviewProps};
use caelus::render::{FlowchartState, SvgDomRenderer};
use leptos::html::Textarea;
use leptos::leptos_dom::helpers::document;
use leptos::mount::mount_to;
use leptos::prelude::*;
use web_sys::wasm_bindgen::JsCast;

#[component]
fn Editor(mut renderer: SvgDomRenderer, errors: WriteSignal<String>) -> impl IntoView {
    let input_text: NodeRef<Textarea> = NodeRef::new();
    let on_submit = move |_ev| {
        let source = input_text.get().expect("textarea must be mounted").value();
        match fistula::parse_string(&source) {
            Ok(ast) => {
                renderer.clear();
                let Some(root) = fistula::record_ast(ast).collect_to_node() else {
                    *errors.write() = "empty flowchart".to_string();
                    return;
                };
                render(&mut renderer, root);
            }
            Err(p) => *errors.write() = p.to_string(),
        }
    };
    view! {
        <p>Editor</p>
        <button on:click=on_submit>Ready</button>
        <textarea node_ref=input_text>
r#"
term "start"
io "x"
do "y"

if "??" {
  do "z"
  io "w"
} else {
  do "8"
}

term "end""#
        </textarea>
    }
}

#[component]
fn Errors(errors: ReadSignal<String>) -> impl IntoView {
    view! {
        <pre>{errors}</pre>
    }
}

fn element_by_id<T: JsCast>(id: &str) -> Option<T> {
    document()
        .get_element_by_id(id)
        .and_then(|x| x.dyn_into().ok())
}

fn main() {
    console_error_panic_hook::set_once();
    let units = UnitConfig::default();
    let (flowchart_read, flowchart_write) = signal(FlowchartState::default());
    let renderer = SvgDomRenderer::new(flowchart_write, UnitConfig::default());
    let (errors, errors_write) = signal(String::new());

    mount_to(element_by_id("editor").unwrap(), move || {
        Editor(EditorProps {
            renderer,
            errors: errors_write,
        })
    })
    .forget();

    mount_to(element_by_id("errors").unwrap(), move || {
        Errors(ErrorsProps { errors })
    })
    .forget();

    let fw_read = flowchart_read;
    mount_to(element_by_id("preview").unwrap(), move || {
        Preview(PreviewProps { flowchart: fw_read , units})
    })
    .forget();
}
