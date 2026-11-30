pub mod editor;
pub mod preview;
pub mod render;
pub mod tabs {
    use leptos::{
        html::{a, div}, prelude::*, svg::view,
    };

    #[slot]
    pub struct Tab<'a> {
        pub name: &'a str,
        pub children: Children,
    }

    #[component]
    pub fn Tabs<'a>(tab: Vec<Tab<'a>>) -> impl IntoView {
        // FIXME: This may cause every tab to re-render on switch
        let (current, set_current) = signal(0);
        let (headers, tabs): (Vec<_>, Vec<_>) = tab
            .into_iter()
            .enumerate()
            .map(|(i, tab)| {
                (
                    view! {
                        <a class="tab-link"
                            data-tab-current=move || current.get() == i
                            on:click=move |_ev| *set_current.write() = i>
                            {tab.name}
                        </a>
                    },
                    view! {
                        <div class="tab" data-tab-active=move || current.get() == i>
                            {(tab.children)()}
                        </div>
                    },
                )
            })
            .unzip();
        view! {
            <div class="tabs">
                <nav class="tab-bar">
                { headers.collect_view() }
                </nav>
                // <div class="tab-content">
                { tabs.collect_view() }
                // </div>
            </div>
        }
    }
}
