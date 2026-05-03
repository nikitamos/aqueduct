namespace FlowchartRecorder

open System
open System.Globalization
open System.IO
open Nodes
open Utils

module Rendering =
    let private (~%%) = FormattableString.Invariant

    type LengthUnit =
        | NodeDistanceX
        | NodeDistanceY
        | SizeA
        | SizeB
        | ArrowOffset

        override this.ToString() =
            match this with
            | NodeDistanceX -> @"\wnodedistance"
            | NodeDistanceY -> @"\nodedistance"
            | SizeA -> @"\sizea"
            | SizeB -> @"\sizeb"
            | ArrowOffset -> @"\aroft"

        static member (*)(measure: float, unit: LengthUnit) = { Measure = measure; Unit = unit }

    and LengthSpec =
        { Measure: float
          Unit: LengthUnit }

        override this.ToString() =
            match this.Measure with
            | 0.0 -> "0mm"
            | _ -> %% $"{this.Measure}{this.Unit}"

        static member (*)(multiple: float, len: LengthSpec) =
            { len with
                Measure = multiple * len.Measure }

    let ZERO_LEN: LengthSpec = { Measure = 0.0; Unit = NodeDistanceX }

    type RelativeLocation =
        { ShiftX: LengthSpec
          ShiftY: LengthSpec }

        static member compose x y = { ShiftX = x; ShiftY = y }

        override l.ToString() : string =
            %% $"above right={l.ShiftY} and {l.ShiftX}"

        // TODO: move the following for functions to LengthSpec
        static member dRight = flip (*) NodeDistanceX
        static member dLeft = (*) -1.0 << RelativeLocation.dRight
        static member dAbove = flip (*) NodeDistanceY
        static member dBelow = (*) -1.0 << RelativeLocation.dAbove

        static member right = flip RelativeLocation.compose ZERO_LEN << RelativeLocation.dRight
        static member left = flip RelativeLocation.compose ZERO_LEN << RelativeLocation.dLeft

        static member below = RelativeLocation.compose ZERO_LEN << RelativeLocation.dBelow

        static member above = RelativeLocation.compose ZERO_LEN << RelativeLocation.dAbove

    let (+-|) x y = RelativeLocation.compose x y
    let (+|-) y x = x +-| y

    [<System.Obsolete>]
    let stringifyLoc (loc: RelativeLocation list) = loc.ToString()

    let location (w: TextWriter) (l: RelativeLocation) (relativeId: uint64) = w.Write("{0} of n{1}", l, relativeId)

    type NodeWriteInfo =
        { Name: string
          Text: string
          TikzType: string
          Location: Option<RelativeLocation * uint64> }

    let auxOfId id : Node =
        let id = id + 0x8000000000000000UL

        { Id = id
          Text = ""
          Type = AuxNone <| %% $"n{id}"
          RightWidth = 0L
          LeftWidth = 0L
          TreeDepth = 1L }

    let writeNode (w: TextWriter) info =
        w.Write $@"\node ({info.Name}) [{info.TikzType}"

        match info.Location with
        | Some(loc, rel) ->
            w.Write ", "
            location w loc rel
        | None -> ()

        w.WriteLine $"] {{{info.Text}}};"

    let constructInfo (node: Node) location rel =
        let spam = $" ({node.Id}) {node.LeftWidth} L {node.TreeDepth} R {node.RightWidth}"
        // let spam = ""

        { Name = $"n{node.Id}"
          Location = location |> Option.map (fun l -> (l, rel))
          Text = $"{node.Text} {spam}"
          TikzType = nodeTypeTikz node.Type }

    let auxOfIdWrite w (rel: Node) loc =
        let n = auxOfId rel.Id
        writeNode w <| constructInfo n loc rel.Id
        n

    let auxInfo parent (name: string) location =
        { Name = name
          Location = location |> Option.map (fun l -> l, parent.Id)
          Text = ""
          TikzType = "" }

    let addLine (writer: TextWriter) src dest =
        writer.WriteLine $@"\draw [line] (n{src}) -- (n{dest});"

    type ArrowTip =
        | Line
        | Arrow
        | DotArrow

        override this.ToString() =
            match this with
            | Line -> "line"
            | Arrow -> "arrow"
            | DotArrow -> "dothead"

    type ArrowShape =
        | Straight
        | LeftDown
        | DownLeft
        | RightUp
        | UpRight

        override this.ToString() : string =
            match this with
            | Straight -> "--"
            | LeftDown
            | RightUp -> "-|"
            | DownLeft
            | UpRight -> "|-"

    let transposeArrow =
        function
        | Straight -> Straight
        | LeftDown -> DownLeft
        | DownLeft -> LeftDown
        | RightUp -> UpRight
        | UpRight -> RightUp

    let RightDown = LeftDown
    let DownRight = DownLeft
    let LeftUp = RightUp
    let UpLeft = UpRight

    type Port =
        { NodeName: string
          Port: string option
          ShiftX: LengthSpec
          ShiftY: LengthSpec }

        static member node(node: Node) =
            { NodeName = $"n{node.Id}"
              Port = None
              ShiftX = ZERO_LEN
              ShiftY = ZERO_LEN }

        static member north dh (node: Node) =
            { NodeName = $"n{node.Id}"
              Port = Some "north"
              ShiftX = ZERO_LEN
              ShiftY = dh }

        static member south dh (node: Node) =
            { NodeName = $"n{node.Id}"
              Port = Some "south"
              ShiftX = ZERO_LEN
              ShiftY = dh }

        static member center(node: Node) =
            { NodeName = $"n{node.Id}"
              Port = Some "center"
              ShiftX = ZERO_LEN
              ShiftY = ZERO_LEN }

        static member aux (main: Node) prefix port x y =
            { NodeName = $"{prefix}__{main.Id}"
              Port = Some port
              ShiftX = x
              ShiftY = y }

        static member auxCreate prefix (main: Node) port x y location =
            let name = $"{prefix}__{main.Id}"

            { NodeName = name
              Port = Some port
              ShiftX = x
              ShiftY = y },
            auxInfo main name location

        override this.ToString() : string =
            // TODO: does TikZ have "default" port?
            let port = Option.map (fun x -> $".{x}") this.Port -? ""
            %% $"([yshift={this.ShiftY}, xshift={this.ShiftX}] {this.NodeName}{port})"

    [<Obsolete("Use addConnection2 instead")>]
    let inline addConnection (w: TextWriter) conn shape (src: Node) (dst: Node option) =
        Option.map (fun (dst: Node) -> w.WriteLine $@"\draw [{conn}] (n{src.Id}) {shape} (n{dst.Id});") dst

    let inline addConnection2 (w: TextWriter) tip shape (src: Port) (dst: Port) =
        w.WriteLine(@"\draw [{0}] {1} {2} {3};", tip, src, shape, dst)

    let inline place loc (par: Node) = (loc, par.Id)

    let mergeNarrow (w: TextWriter) (l: Port) (r: Port) (dst: Port) =
        addConnection2 w Line Straight l dst
        addConnection2 w DotArrow DownLeft r { dst with ShiftY = 1.0 * ArrowOffset }

    let mergeWide (w: TextWriter) (l: Port) (r: Port) (dst: Port) =
        let lp = { dst with ShiftY = 2.0 * ArrowOffset }
        addConnection2 w DotArrow DownRight l lp
        addConnection2 w DotArrow DownLeft r lp
        addConnection2 w Line Straight lp dst

    let rec serializeNode (writer: TextWriter) n location par =
        let addConnection = addConnection writer
        let addConnection2 = addConnection2 writer
        let below x = RelativeLocation.below x |> Some

        let belowRight y x =
            RelativeLocation.dRight x +-| RelativeLocation.dBelow y |> Some

        let belowLeft y x =
            RelativeLocation.dLeft x +-| RelativeLocation.dBelow y |> Some

        let aboveLeft y x =
            RelativeLocation.dLeft x +-| RelativeLocation.dAbove y |> Some

        match n with
        | None -> None
        | Some n ->
            // Write self
            constructInfo n location par |> writeNode writer

            let auxWrite (p, n) =
                writeNode writer n
                p

            match n.Type with
            | Terminal cons
            | Io cons
            | Process cons ->
                let res = serializeNode writer cons (below 1.0) n.Id
                Option.map (fun (next: Node) -> addLine writer n.Id next.Id) cons |> ignore
                res +? n
            | AuxNone _ -> Some n
            | PreconditionLoop(body, cons) ->
                // serialize body
                let bodyBot = serializeNode writer (Some body) (below 1.0) n.Id |> Option.get
                addConnection2 Line Straight (Port.node n) (Port.node body)

                let nextIterPort =
                    auxWrite (
                        Port.auxCreate
                        <| "ret_top_left"
                        <| n
                        <| "center"
                        <| ZERO_LEN
                        <| ZERO_LEN
                        <| Some(-float(body.LeftWidth) * NodeDistanceX +-| 0.51 * NodeDistanceY)
                    )

                let bodyBotPort = Port.south ZERO_LEN bodyBot
                addConnection2 Line LeftUp bodyBotPort nextIterPort

                let topPort =
                    { Port = Some "center"
                      ShiftX = ZERO_LEN
                      ShiftY = 0.51 * NodeDistanceY
                      NodeName = $"n{n.Id}" }

                addConnection2 DotArrow Straight nextIterPort topPort
                addConnection2 Line Straight topPort (Port.node n)

                let cons =
                    match cons with
                    | Some(c) ->
                        let bottom =
                            serializeNode writer cons (Some <| RelativeLocation.below 1.0) bodyBot.Id

                        let exitPort =
                            auxWrite (
                                Port.auxCreate
                                <| "exit"
                                <| c
                                <| "center"
                                <| ZERO_LEN
                                <| ZERO_LEN
                                <| Some(float (body.RightWidth+1L) * NodeDistanceX +-| 0.54 * NodeDistanceY) // TODO: width of right subtree
                            )

                        addConnection2 Line RightDown (Port.node n) exitPort
                        addConnection2 Arrow LeftDown exitPort (Port.node c)
                        bottom
                    | None -> None

                // serialize cons
                cons +? bodyBot
            | Decision(l, r, cons) ->
                let leftShift = Option.map getRightWidth l -? 0L
                let rightShift = Option.map getLeftWidth r -? 0L + 1L
                let leftBot = serializeNode writer l (belowLeft 1 <| float leftShift) n.Id
                let rightBot = serializeNode writer r (belowRight 1 <| float rightShift) n.Id

                let leftArrowShape = if leftShift = 0 then Straight else LeftDown
                addConnection Arrow leftArrowShape n l |> ignore
                addConnection Arrow RightDown n r |> ignore

                // let u = (flip (-)) << getDepth
                let consLocation = below << max 1.0 <| float (n.TreeDepth - cons.TreeDepth)

                let reconcilePort =
                    if cons.Type.IsAuxNone then
                        Port.south ZERO_LEN cons
                    else
                        // TODO: make the behaviour configurable
                        // Port.node cons
                        Port.north ZERO_LEN cons

                let consBottom = serializeNode writer (Some cons) consLocation n.Id

                let rightSrc =
                    Option.map Port.node rightBot
                    --? fun () ->
                        let p =
                            auxWrite (
                                Port.auxCreate
                                <| "right"
                                <| n
                                <| "center"
                                <| ZERO_LEN
                                <| ZERO_LEN
                                <| Some(RelativeLocation.right 1.0)
                            )

                        addConnection2 Line Straight (Port.node n) p
                        p

                if leftShift = 0 then
                    mergeNarrow writer
                else
                    mergeWide writer
                <| (Port.node <| leftBot -? n)
                <| rightSrc
                <| reconcilePort

                consBottom
