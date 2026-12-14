use std::rc::Rc;

use aqueduct::{UnitConfig, nodes::Node, rendering::latex::LaTeXRenderer};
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

    let base_name = move || base_name(input.get().map(|i| i.value()));
    let prepare_latex = move |_| {
        let mut buffer = Vec::<u8>::new();
        let units = units.get_untracked();
        let mut renderer = LaTeXRenderer::open_with_units(&mut buffer, &units);
        if let Some(node) = flowchart.get_untracked() {
            aqueduct::rendering::render(&mut renderer, node);
            drop(renderer);
            let Some(a) = anchor.get() else { return };
            let url = make_blob_url(&buffer, "application/x-tex");
            a.set_href(&url);
            a.set_download(&format!("{}.tex", base_name()));
            a.click();
        }
    };

    let prepare_svg = move |_| {
        // An empty source clears the preview; do not export the empty SVG
        // shell that remains in the DOM.
        if flowchart.get_untracked().is_none() {
            return;
        }
        let Some(svg) = document().get_element_by_id("flowchart-preview") else {
            return;
        };
        // TODO: properly access the Preview component
        let Some(a) = anchor.get() else { return };
        // FIXME: does it output UTF-8?
        let url = make_blob_url(svg.outer_html(), "image/svg+xml");
        a.set_href(&url);
        a.set_download(&format!("{}.svg", base_name()));
        a.click();
    };

    view! {
        <div id="export">
            <input class="export-input" value="flowchart" placeholder="File base name" node_ref=input/>
            <button on:click=prepare_latex class="export-button">"Download LaTeX File (TikZ)"</button>
            <button on:click=prepare_svg class="export-button">"Download SVG"</button>
            <a node_ref=anchor style="display:hidden;"></a>
        </div>
    }
}

/// File base name used by both export buttons.
///
/// An empty input falls back to `flowchart`.
fn base_name(value: Option<String>) -> String {
    value
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "flowchart".to_string())
}

fn make_blob_url(buffer: impl AsRef<[u8]>, mime: &str) -> String {
    // // SAFETY: buffer is not mutated by Rust, and is dropped after the array
    // Actually, I am not sure about the blob's lifetime
    // let u8array = unsafe { Uint8Array::view(buffer.as_ref()) };
    let u8array = Uint8Array::new_from_slice(buffer.as_ref());
    let array = Array::new();
    array.push(&u8array);
    let blob_options = BlobPropertyBag::new();
    blob_options.set_type(mime);
    let blob = Blob::new_with_u8_array_sequence_and_options(&array, &blob_options)
        .expect("Failed to construct Blob form LaTeX");

    Url::create_object_url_with_blob(&blob).expect("Failed to create url to blob")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_name_falls_back_to_flowchart() {
        // Arrange / Act / Assert
        assert_eq!(base_name(None), "flowchart");
        assert_eq!(base_name(Some(String::new())), "flowchart");
    }

    #[test]
    fn base_name_keeps_user_input() {
        // Arrange / Act
        let name = base_name(Some("diagram".to_string()));

        // Assert
        assert_eq!(name, "diagram");
    }
}
