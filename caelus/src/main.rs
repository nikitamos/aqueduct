use leptos::leptos_dom::helpers::document;
use leptos::prelude::*;
use web_sys::HtmlElement;
use web_sys::wasm_bindgen::JsCast;

#[component]
fn Editor() -> impl IntoView {
    view! {
        <textarea>"Hello?"</textarea>
    }
}


fn element_by_id<T: JsCast>(id: &str) -> Option<T> {
    document().get_element_by_id(id).and_then(|x| x.dyn_into().ok())
}

fn main() {
    console_error_panic_hook::set_once();
    let h = leptos::mount::mount_to(element_by_id("editor").unwrap(), Editor);
    std::mem::forget(h);
}
