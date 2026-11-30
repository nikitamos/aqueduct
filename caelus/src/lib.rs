pub mod editor;
pub mod preview;
pub mod render;
pub mod tabs {
    use leptos::{
        html::{a, div},
        prelude::*,
    };

    #[slot]
    pub struct Tab<'a> {
        pub name: &'a str,
        pub children: ChildrenFn,
    }

    #[component]
    pub fn Tabs<'a>(tab: Vec<Tab<'a>>) -> impl IntoView {
        let (headers, tabs): (Vec<_>, Vec<_>) = tab
            .into_iter()
            .enumerate()
            .map(|(i, tab)| {
                (
                    {
                        a().class("tab-link")
                            .child(tab.name)
                            .attr("data-tab-current", i == 0)
                    },
                    (*tab.children)(),
                )
            })
            .unzip();
        view! {
            <div class="tabs">
                <nav class="tab-bar">
                { headers.collect_view() }
                </nav>
                <div class="tab-content">
                { tabs.collect_view() }
                // TODO: render here content of currently selected tab
                </div>
            </div>
        }
    }
}
