use aqueduct::{
    UnitConfig,
    rendering::{BlockShape, LengthSpec, arrow::ArrowTip},
};
use glam::{Vec2, vec2};
use leptos::{html::div, logging::log, prelude::*};

use crate::render::{DomArrow, DomBlock, FlowchartState};
#[component]
fn SvgDefinitions(units: ReadSignal<UnitConfig>) -> impl IntoView {
    let a = move || units.get().size_a;
    let b = move || units.get().size_b;
    let basic_thin = move || units.get().basic_thin;
    let ha = move || a() / 2.0;
    let hb = move || b() / 2.0;
    let qa = move || a() / 4.0;
    let _qb = move || b() / 4.0;
    let _a_3_4 = move || 0.75 * b();
    let b_qa = move || b() - qa();
    let bias = move || basic_thin() / 2.0;
    let bias = move || format!("translate({},{})", bias(), bias());

    view! {
        <style> r#"
            .block-text {
                font-size: 2pt;
                justify-content: center;
                text-align: center;
                align-items: center;
                display: flex;
            }"#
        </style>
        <defs>
        <!-- Arrow tips -->
        <!-- TODO: scale with line -->
        <!-- Arrow conventions: We assume that unmodified arrow points leftwards          -->
        <path id="tip-arrow" d="M 0 0.9 L 2.12 0 V 1.8 L 0 0.9" stroke="none" fill="var(--frontend-fwc, black)" />
        <symbol id="tip-dotted">
            <circle r="1.06" cx="1.06" cy="1.06" fill="var(--frontend-fwc, black)" stroke="none" />
            <use href="#tip-arrow" transform="translate(2.12,0.16)" />
        </symbol>

        <!-- Blocks -->
        <symbol id="rect">
            <rect width={b} height={a} stroke-width=basic_thin stroke="var(--frontend-fwc, black)" fill="transparent" transform=bias/>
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
                     transform=bias
                     stroke="var(--frontend-fwc, black)" fill="transparent"></path>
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
                transform=bias
                stroke="var(--frontend-fwc, black)" fill="transparent" />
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
                stroke-width=basic_thin stroke="var(--frontend-fwc, black)" fill="transparent" transform=bias/>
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
        <svg width="100%" height="100%" viewBox=move || format!("{} {} {} {}",
            flowchart.read().top_left().x,
            flowchart.read().top_left().y,
            flowchart.read().size().x,
            flowchart.read().size().y,
        ) xmlns="http://www.w3.org/2000/svg" id="flowchart-preview">
        <SvgDefinitions units/>

        {move || flowchart.read().blocks.values()
                .cloned()
                .map(|block|
                    Block(BlockProps { block, units })
                ).collect_view()}

        {move || flowchart.read().arrows.iter()
            .map(|arrow|
                Arrow(ArrowProps { arrow, units })
            ).collect_view()}

    </svg>
    }
}

fn end_bias(tip: ArrowTip, rotation: f32) -> Vec2 {
    (match rotation {
        0.0 => Vec2::X,
        90.0 => Vec2::Y,
        180.0 => Vec2::NEG_X,
        270.0 => Vec2::NEG_Y,
        _ => Vec2::ZERO,
    }) * (match tip {
        ArrowTip::Line => 0.0,
        ArrowTip::Arrow => 2.05,
        ArrowTip::DotArrow => 2.1 + 1.01,
    })
}

fn tip_bias(tip: ArrowTip) -> Vec2 {
    match tip {
        ArrowTip::Line => Vec2::ZERO,
        ArrowTip::Arrow => vec2(0.0, -0.9),
        ArrowTip::DotArrow => vec2(-1.06, -1.06),
    }
}

#[component]
fn Arrow<'a>(
    #[prop(name = "arrow")] DomArrow {
        begin,
        midway,
        end,
        tip,
        tip_rotation,
    }: &'a DomArrow,
    units: ReadSignal<UnitConfig>,
) -> impl IntoView + use<> {
    let bias = Vec2::splat(units.get_untracked().basic_thin) / 2.0;
    let tip_name = match tip {
        aqueduct::rendering::arrow::ArrowTip::Line => None,
        aqueduct::rendering::arrow::ArrowTip::Arrow => Some("#tip-arrow"),
        aqueduct::rendering::arrow::ArrowTip::DotArrow => Some("#tip-dotted"),
    };

    let tip_rotation = tip_rotation.clone();
    let tip_bias = tip_bias(*tip);
    let line_end = end + end_bias(*tip, tip_rotation);
    let end = end.clone();
    view! {
        <g transform=format!("translate({},{})", bias.x, bias.y)>
            <path d=match *midway {
                Some(m) => format!("M {} {} L {} {} L {} {}", begin.x, begin.y, m.x, m.y, line_end.x, line_end.y),
                None => format!("M {} {} L {} {}", begin.x, begin.y, line_end.x, line_end.y),
            } stroke-width=units.get_untracked().basic_thin
            stroke="var(--frontend-fwc, black)"
            fill="none"
            />
            <Show
                when=move || tip_name.is_some()>
                    <use
                        href=tip_name
                        // 0.9 is half-height of the arrow
                        transform=format!("translate({}, {}) rotate({tip_rotation}) translate({}, {})", end.x, end.y, tip_bias.x, tip_bias.y)
                        />
            </Show>
        </g>
    }
}

fn textbox_size(shape: BlockShape, units: ReadSignal<UnitConfig>) -> Vec2 {
    let units = units.get();
    match shape {
        BlockShape::Rect => vec2(units.size_b, units.size_a),
        BlockShape::Terminal => vec2(units.size_b - 0.5 * units.size_a, 0.5 * units.size_a),
        BlockShape::Parallelogram => vec2(units.size_b - 0.5 * units.size_a, units.size_a),
        BlockShape::ChamferedRectUp => todo!(),
        BlockShape::ChamferedRectDown => todo!(),
        BlockShape::Diamond => vec2(0.5 * units.size_b, 0.5 * units.size_a),
        BlockShape::Circle => todo!(),
        BlockShape::Invisible => Vec2::ZERO,
    }
}

#[component]
fn Block(block: DomBlock, units: ReadSignal<UnitConfig>) -> Option<impl IntoView> {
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
    let text_size = textbox_size(block.shape, units);
    let text_position = block.center_position - text_size / 2.0;
    let position = block.center_position - 0.5 * block.size;
    Some(view! {
        <use href={shape} x={position.x} y={position.y}/>
        <foreignObject x={text_position.x} y={text_position.y} width={text_size.x} height={text_size.y}>
        {div().class("block-text").attr("xmlns", "http://www.w3.org/1999/xhtml").child(block.text).into_view()}
        </foreignObject>
    })
}
