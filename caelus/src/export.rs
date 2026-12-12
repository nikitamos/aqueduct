use std::rc::Rc;

use aqueduct::{
    UnitConfig, nodes::Node, recorder::DynamicFlowchart, rendering::latex::LaTeXRenderer,
};
use leptos::prelude::*;
use web_sys::{
    Blob, BlobPropertyBag, Url,
    js_sys::{Array, Uint8Array},
};

#[component]
pub fn Export(
    flowchart: ReadSignal<Option<Rc<Node>>, LocalStorage>,
    units: ReadSignal<UnitConfig>,
) -> impl IntoView {
    let anchor: NodeRef<leptos::html::A> = NodeRef::new();
    let input: NodeRef<leptos::html::Input> = NodeRef::new();
    let prepare_latex = move |_| {
        let mut buffer = Vec::<u8>::new();
        let mut renderer = LaTeXRenderer::open(&mut buffer);
        if let Some(node) = flowchart.get_untracked() {
            aqueduct::rendering::render(&mut renderer, node);
            drop(renderer);
            let Some(a) = anchor.get() else { return };

            // SAFETY: buffer is not mutated by Rust, and is dropped after the array
            let u8array = unsafe { Uint8Array::view(&buffer[..]) };
            let array = Array::new();
            array.push(&u8array);
            let blob_options = BlobPropertyBag::new();
            blob_options.set_type("application/x-tex");
            let blob = Blob::new_with_u8_array_sequence_and_options(&array, &blob_options)
                .expect("Failed to construct Blob form LaTeX");
            let url =
                Url::create_object_url_with_blob(&blob).expect("Failed to create url to blob");

            a.set_href(&url);
            let base_name = input
                .get()
                .map(|i| {
                    let v = i.value();
                    if v.is_empty() {
                        "flowchart".to_string()
                    } else {
                        v
                    }
                })
                .unwrap_or_else(|| "flowchart".to_string());
            a.set_download(&format!("{base_name}.tex"));
            a.click();
        }
    };
    view! {
        <input class="export-input" value="flowchart" placeholder="File base name" node_ref=input/>
        <button on:click=prepare_latex class="export-button">"Download LaTeX File (TikZ)"</button>
        <button class="export-button">"Download SVG"</button>
        <a node_ref=anchor style="display:hidden;"></a>
    }
}
