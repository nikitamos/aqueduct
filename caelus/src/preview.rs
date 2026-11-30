use aqueduct::UnitConfig;
use glam::vec2;
use leptos::{logging::log, prelude::*};

use crate::render::{DomArrow, DomBlock, FlowchartState};
#[component]
fn SvgDefintions(units: ReadSignal<UnitConfig>) -> impl IntoView {
    let a = move || units.get().size_a;
    let b = move || units.get().size_b;
    let basic_thin = move || units.get().basic_thin;
    let ha = move || a() / 2.0;
    let hb = move || b() / 2.0;
    let qa = move || a() / 4.0;
    let qb = move || b() / 4.0;
    let a_3_4 = move || 0.75 * b();
    let b_qa = move || b() - qa();
    let bias = move || basic_thin() / 2.0;
    let bias = move || format!("translate({},{})", bias(), bias());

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
            <rect width={b} height={a} stroke-width=basic_thin stroke="green" fill="transparent" transform=bias.clone()/>
        </symbol>
        <symbol id="diamond">
            <path d=move || format!(
                    "M {hb} 0
                     L {b} {ha}
                     L {hb} {a}
                     L 0 {ha}
                     L {hb} 0",
                     hb=hb(),b=b(),a=a(),ha=ha())
                     stroke-width=basic_thin
                     transform=bias.clone()
                     stroke="blue" fill="transparent"></path>
        </symbol>
        <symbol id="terminal">
            <path
                d=move || format!("
                M {qa} 0
                L {b_qa} 0
                A {qa} {qa} 0 0 1 {b_qa} {ha}
                L {qa} {ha}
                A {qa} {qa} 0 0 1 {qa} 0
                ", qa=qa(),b_qa=b_qa(),ha=ha())
                stroke-width=basic_thin
                transform=bias.clone()
                stroke="yellow" fill="transparent" />
        </symbol>
        <symbol id="io">
            <!-- 0.25a -->
            <g>
            <path
                d=move || format!("
                M {qa} 0
                L {b} 0
                L {b_qa} {a}
                L 0 {a}
                L {qa} 0
                ",
                qa=qa(),b=b(),a=a(),b_qa=b_qa())
                stroke-width=basic_thin stroke="blue" fill="transparent" transform=bias/>
            </g>
        </symbol>
    </defs>}
}

#[component]
pub fn Preview(
    flowchart: ReadSignal<FlowchartState>,
    units: ReadSignal<UnitConfig>,
) -> impl IntoView {
    view! {
        <p>"Preview"</p>
        <svg width="100%" height="100%" viewBox=move || format!("{} {} {} {}",
            flowchart.read().top_left().x,
            flowchart.read().top_left().y,
            flowchart.read().size().x,
            flowchart.read().size().y,
        ) xmlns="http://www.w3.org/2000/svg" id="flowchart-preview">
        <SvgDefintions units/>

        <For
            each=move || flowchart.read().blocks.clone()
            key=|v|v.0
            let((_, block))
            >
            <Block block/>
        </For>

        {move || flowchart.read().arrows.iter()
            .map(|arrow| view! {
                <Arrow arrow units/>
            }).collect_view()}

    </svg>
    }
}

#[component]
fn Arrow<'a>(
    #[prop(name = "arrow")] DomArrow {
        begin,
        midway,
        end,
        tip,
    }: &'a DomArrow,
    units: ReadSignal<UnitConfig>,
) -> impl IntoView + use<> {
    view! {
        <path d=match *midway {
            Some(m) => format!("M {} {} L {} {} L {} {}", begin.x, begin.y, m.x, m.y, end.x, end.y),
            None => format!("M {} {} L {} {}", begin.x, begin.y, end.x, end.y),
        } stroke-width=units.get_untracked().basic_thin stroke="aqua" fill="none"/>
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
        aqueduct::rendering::BlockShape::Invisible => {
            log!("invisible node at {}", block.center_position);
            return None;
        }
    };
    let position = block.center_position - 0.5 * block.size;
    Some(view! {
        <use href={shape} x={position.x} y={position.y} data-debug=block.text/>
    })
}
