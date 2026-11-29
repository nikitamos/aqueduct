use aqueduct::UnitConfig;
use glam::vec2;
use leptos::prelude::*;

use crate::render::{DomBlock, FlowchartState};
#[component]
fn SvgDefintions() -> impl IntoView {
    view! {
        <defs>
        <!-- Arrow tips -->
        <!-- TODO: scale with line -->
        <!-- Arrow conventions: We assume that unmodified arrow points leftwards          -->
        <path id="tip-arrow" d="M 0 0.9 L 2.12 0 V 1.8 L 0 0.9" stroke="none" fill="black" />
        <symbol id="tip-dotted">
            <circle r="1.06" cx="1.06" cy="1.06" fill="black" stroke="none" />
            <use href="#tip-arrow" transform="translate(2.12,0.16)" />
        </symbol>

        <!-- Blocks -->
        <symbol id="rect">
            <rect width="20" height="15" stroke="green" fill="transparent" />
        </symbol>
        <symbol id="diamond">
            <path d="M 10 0 L 20 7.5 L 10 15 L 0 7.5 L 10 0" stroke="blue" fill="transparent"></path>
        </symbol>
        <symbol id="terminal">
            <!-- h = 0.5a, r=0.25a -->
            <!-- FIXME: it uses B instead of A -->
            <path
                d="
                M  5 0
                L 15 0
                A 5 5 0 0 1 15 10
                L  5 10
                A 5 5 0 0 1 5 0
            "
                stroke="yellow" fill="transparent" />
        </symbol>
        <symbol id="io">
            <!-- 0.25a -->
            <path
                d="
                M 3.75 0
                L 20 0
                L 16.25 15
                L 0 15
                L 3.75 0
                "
                stroke="blue" fill="transparent" />
        </symbol>
    </defs>}
}

#[component]
pub fn Preview(flowchart: ReadSignal<FlowchartState>) -> impl IntoView {
    view! {
        <p>"Preview"</p>
        <!-- Convention: all units are mm -->
        <svg width="300" height="200" xmlns="http://www.w3.org/2000/svg">
        <SvgDefintions/>

        <For
            each=move || flowchart.read().blocks.clone()
            key=|v|v.0
            let((_, block))
            >
            <Block block/>
        </For>
        <use href="#rect" x="20" />

        // <use href="#diamond" x="20" />
        // <use href="#terminal" x="20" transform="" />
        // <use href="#io" x="40" y="40" />
        // <use href="#tip-arrow" x="40" y="40" fill="cyan" />
        // <use href="#tip-dotted" x="50" y="40" fill="cyan" transform="translate(-1.06,-1.06)"/>
        // <use href="#tip-dotted" fill="cyan" transform="translate(50, 40) rotate(270) translate(-1.06,-1.06)" />


    </svg>
    }
}
#[component]
fn Block(block: DomBlock) -> Option<impl IntoView> {
    let shape = match block.shape {
        aqueduct::rendering::BlockShape::Rect => "#rect",
        aqueduct::rendering::BlockShape::Terminal => "#terminal",
        aqueduct::rendering::BlockShape::Parallelogram => "#io",
        aqueduct::rendering::BlockShape::ChamferedRectUp => todo!(),
        aqueduct::rendering::BlockShape::ChamferedRectDown => todo!(),
        aqueduct::rendering::BlockShape::Diamond => "#diamond",
        aqueduct::rendering::BlockShape::Circle => todo!(),
        aqueduct::rendering::BlockShape::Invisible => return None,
    };
    let offset = vec2(50.0, 50.0);
    let position = block.center_position - 0.5 * block.size + offset;
    Some(view! {
        <use href={shape} x={position.x} y={position.y}/>
    })
}
