pub mod preview {
    use leptos::prelude::*;
    #[component]
    pub fn Preview() -> impl IntoView {
        // leptos::html::ele
    }

    mod flowchart_renderer {
        use aqueduct::rendering::*;
        use glam::Vec2;
        use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, wasm_bindgen::JsCast};
        pub struct CanvasRenderer {
            canvas: HtmlCanvasElement,
            context: CanvasRenderingContext2d,
            origin: Vec2,
            grid: Vec2,
            size_a: f32,
            size_b: f32,
            arrow_offset: f32,
        }
        impl aqueduct::rendering::Renderer for CanvasRenderer {
            fn add_arrow(&mut self, arrow: arrow::Arrow) -> std::io::Result<()> {
                // self.canvas.get_context("2d").unwrap().unwrap().dyn_into().unwrap();
                self.context.begin_path();
                self.context.stroke();
                Ok(())
            }

            fn add_block(
                &mut self,
                location: location::Location<aqueduct::nodes::NodeId>,
                block: aqueduct::rendering::Block,
            ) -> std::io::Result<aqueduct::nodes::NodeId> {
                todo!()
            }
        }
        impl CanvasRenderer {}
    }
}
