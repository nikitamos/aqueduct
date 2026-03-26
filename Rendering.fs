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

    let writeNode (w: TextWriter) info =
        w.Write $@"\node ({info.Name}) [{info.TikzType}"

        match info.Location with
        | Some(loc, rel) ->
            w.Write ", "
            location w loc rel
        | None -> ()

        w.WriteLine $"] {{{info.Text}}};"

    let constructInfo (node: Node) location rel =
        { Name = $"n{node.Id}"
          Location = location |> Option.map (fun l -> (l, rel))
          Text = $"{node.Text} ({node.Id}) {node.LeftWidth} L {node.TreeDepth} R {node.RightWidth}"
          TikzType = nodeTypeTikz node.Type }

    let auxInfo parent (name: string) location =
        { Name = name
          Location = location |> Option.map (fun l -> l, parent.Id)
          Text = ""
          TikzType = "" }

    let addLine (writer: TextWriter) src dest =
        writer.WriteLine $"\draw [line] (n{src}) -- (n{dest});"

    type Connection =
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

        static member auxCreate (main: Node) prefix port x y location =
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

    let inline addConnection (w: TextWriter) conn shape (src: Node) (dst: Node option) =
        Option.map (fun (dst: Node) -> w.WriteLine $"\draw [{conn}] (n{src.Id}) {shape} (n{dst.Id});") dst

    let inline addConnection2 (w: TextWriter) conn shape (src: Port) (dst: Port) =
        w.WriteLine("\draw [{0}] {1} {2} {3};", conn, src, shape, dst)

    let inline place loc (par: Node) = (loc, par.Id)

    let rec serializeNode (writer: TextWriter) n location par =
        let addConnection = addConnection writer
        let addConnection2 = addConnection2 writer
        let below x = RelativeLocation.below x |> Some

        let belowRight y x =
            RelativeLocation.dRight x +-| RelativeLocation.dBelow y |> Some

        let belowLeft y x =
            RelativeLocation.dLeft x +-| RelativeLocation.dBelow y |> Some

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
                Option.orElse cons res
            | Decision(l, r, cons) ->
                let leftShift = Option.map getRightWidth l -? 0L
                let rightShift = Option.map getLeftWidth r -? 0L + 1L
                let leftBot = serializeNode writer l (belowLeft 1 <| float leftShift) n.Id
                let rightBot = serializeNode writer r (belowRight 1 <| float rightShift) n.Id

                let leftArrowShape = if leftShift = 0 then Straight else LeftDown
                addConnection Arrow leftArrowShape n l |> ignore
                addConnection Arrow RightDown n r |> ignore

                let branchBottom =
                    match leftBot, rightBot with
                    | Some(l), Some(r) -> if l.TreeDepth > r.TreeDepth then leftBot else rightBot
                    | Some(l), None -> leftBot
                    | None, Some(r) -> rightBot
                    | None, None -> None

                let consLocation =
                    below <| float (Option.map ((-) n.TreeDepth << getDepth) cons -? n.TreeDepth)

                let consBottom = uncurry (serializeNode writer cons) (consLocation, n.Id)

                let ret = Option.orElse branchBottom consBottom

                // Reconcile branches
                // If cons is present, reconcile before cons.
                // If cons is not present, add a fictive reconcile node at the point
                // where cons would be drawn and reconcile there.
                System.Console.WriteLine($"Node {n.Id} cons={cons}")

                let reconcilePort =
                    Option.map (Port.north (1.0 * ArrowOffset)) cons // If bottom is present
                    --? fun () ->
                        auxWrite (
                            Port.auxCreate n "aux0" "center" ZERO_LEN (1.0 * ArrowOffset)
                            <| Option.map
                                (fun (x: RelativeLocation) ->
                                    { x with
                                        ShiftY =
                                            { x.ShiftY with
                                                Measure = x.ShiftY.Measure + 0.5 } })
                                consLocation
                        )


                // If left subtree is empty, draw straight arrow
                // If left subtree is shifted, draw arrow to the aux node
                Option.map (fun src -> addConnection Arrow (transposeArrow leftArrowShape) src cons) leftBot
                |> ignore

                // If right subtree is empty, add an auxiliary node to draw arrows
                if rightBot.IsSome then
                    System.Console.WriteLine("{0}", rightBot.Value)
                else
                    System.Console.WriteLine("{0} -> none?", rightBot)

                let rightSrc =
                    Option.map Port.node rightBot
                    --? fun () ->
                        let p =
                            auxWrite (
                                Port.auxCreate n "aux1" "center" ZERO_LEN ZERO_LEN
                                <| Some(RelativeLocation.right 1.0)
                            )

                        addConnection2 Line Straight (Port.node n) p
                        p

                addConnection2 DotArrow DownLeft rightSrc reconcilePort
                // Option.map (fun dst -> addConnection2 DotArrow DownLeft rightSrc dst)
                // <| (Option.map <| Port.north (1.0 * ArrowOffset) <| cons)
                // |> ignore

                ret |> Option.orElse <| Some n
