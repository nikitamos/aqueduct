use aqueduct::UnitConfig;
use aqueduct::rendering::render;
use caelus::editor::{Editor, EditorProps};
use caelus::preview::{Preview, PreviewProps};
use caelus::render::{FlowchartState, SvgDomRenderer};
use caelus::tabs::{Tab, Tabs};
use leptos::html::{Div, Textarea, div};
use leptos::leptos_dom::helpers::document;
use leptos::logging::log;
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

#[component]
fn App() -> impl IntoView {
    let units = UnitConfig::default();
    let (flowchart_read, flowchart_write) = signal(FlowchartState::default());
    let renderer = SvgDomRenderer::new(flowchart_write, UnitConfig::default());
    let (errors, errors_write) = signal(String::new());
    view! {
        <div id="editor">
        <Tabs>
            <Tab slot name="Editor">
            <Editor renderer errors=errors_write.clone() />
            </Tab>
            <Tab slot name="Parameters">
                "Not implemented yet"
            </Tab>
        </Tabs>
        </div>
        <div id="preview">
        <Preview flowchart=flowchart_read.clone() units />
        </div>
        <div id="errors">
        <Errors errors />
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to(element_by_id("app_mount").unwrap(), move || App()).forget();
}
