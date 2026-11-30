use aqueduct::UnitConfig;
use aqueduct::rendering::render;
use caelus::preview::{Preview, PreviewProps};
use caelus::editor::{Editor, EditorProps};
use caelus::render::{FlowchartState, SvgDomRenderer};
use leptos::html::{Textarea};
use leptos::leptos_dom::helpers::document;
use leptos::mount::mount_to;
use leptos::prelude::*;
use web_sys::wasm_bindgen::JsCast;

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
        Preview(PreviewProps {
            flowchart: fw_read,
            units,
        })
    })
    .forget();
}
