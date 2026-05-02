namespace FlowchartRecorder

module internal Utils =
    let uncurry f (a, b) = f a b
    let curry f a b = f (a, b)
    let flip f a b = f b a
    let shift3l f a b c = f c a b
    let (+?) opt dflt = Option.orElse (Some dflt) opt
    let (+??) opt dflt = Option.orElse dflt opt
    let (-?) opt dflt = Option.defaultValue dflt opt
    let (--?) opt dflt = Option.defaultWith dflt opt

    let map2 mapping opt1 opt2 =
        (Option.map mapping opt1, Option.map mapping opt2)

    let accOrDefault opt accumulator dflt =
        Option.map (accumulator dflt) opt -? dflt
