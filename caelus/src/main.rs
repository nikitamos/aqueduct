use std::rc::Rc;

use aqueduct::UnitConfig;
use aqueduct::nodes::Node;
use aqueduct::rendering::render;
use caelus::editor::Editor;
use caelus::export::Export;
use caelus::preview::Preview;
use caelus::render::{FlowchartState, SvgDomRenderer};
use caelus::tabs::{Tab, Tabs};
use caelus::units::parse_unit_value;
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
#[component]
fn ValidatedInput(
    get: impl Fn() -> f32 + 'static,
    set: impl Fn(f32) + 'static,
) -> impl IntoView {
    let (error, set_error) = signal(None::<String>);
    view! {
        <div class="validated-input">
            <input type="text" on:input:target=move |ev| {
                match parse_unit_value(&ev.target().value()) {
                    Ok(v) => {
                        set(v);
                        *set_error.write() = None;
                    },
                    Err(e) => *set_error.write() = Some(e),
                }
            } value=format!("{}", get())/>
            <Show
                when=move || error.get().is_some()
            >
            <span class="error">{move || error.read().clone()}</span>
            </Show>
        </div>
    }
}

#[component]
fn Units(units: RwSignal<UnitConfig>) -> impl IntoView {
    view! {
        <div id="units">
            "Size A"
            <ValidatedInput get=move || units.get_untracked().size_a set=move |x| units.write().size_a = x/>
            "Size B"
            <ValidatedInput get=move || units.get().size_b set=move |x| units.write().size_b = x/>
            "Horizontal distance"
            <ValidatedInput get=move || units.get().horizontal_distance set=move |x| units.write().horizontal_distance = x/>
            "Vertical distance"
            <ValidatedInput get=move || units.get().vertical_distance set=move |x| units.write().vertical_distance = x/>
            "Arrow offset"
            <ValidatedInput get=move || units.get().arrow_offset set=move |x| units.write().arrow_offset = x/>
            "Line width"
            <ValidatedInput get=move || units.get().basic_thin set=move |x| units.write().basic_thin = x/>
        </div>
    }
}

fn element_by_id<T: JsCast>(id: &str) -> Option<T> {
    document()
        .get_element_by_id(id)
        .and_then(|x| x.dyn_into().ok())
}

#[component]
fn App() -> impl IntoView {
    let units = RwSignal::new(UnitConfig::default());
    let (flowchart_read, flowchart_write) = signal(FlowchartState::default());
    let (errors, errors_write) = signal(String::new());
    let (unprocessed_flowchart, unprocessed_flowchart_write) = signal_local(None::<Rc<Node>>);

    Effect::new(move || {
        if let Some(node) = unprocessed_flowchart.get() {
            let units = units.get();
            log!("{:?}", &units);
            let mut renderer = SvgDomRenderer::new(flowchart_write, units);
            render(&mut renderer, node);
        } else {
            // The source can become empty; drop the previous diagram instead
            // of showing a flowchart that no longer matches the editor.
            flowchart_write.update(|state| state.clear());
        }
    });
    view! {
        <div id="editor">
        <Tabs>
            <Tab slot name="Editor">
            <Editor flowchart=unprocessed_flowchart_write errors=errors_write />
            </Tab>
            <Tab slot name="Parameters">
                <Units units=units/>
            </Tab>
        </Tabs>
        </div>
        <div id="preview">
        <Tabs>
            <Tab slot name="Preview">
                <Preview flowchart=flowchart_read units=units.read_only() />
            </Tab>
            <Tab slot name="Export">
                <Export flowchart=unprocessed_flowchart units=units.read_only()/>
            </Tab>
        </Tabs>
        </div>
        <div id="errors">
        <Errors errors />
        </div>
    }
}

fn main() {
    console_error_panic_hook::set_once();
    mount_to(element_by_id("app_mount").unwrap(), App).forget();
}
