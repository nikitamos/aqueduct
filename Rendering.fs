namespace FlowchartRecorder

open System.IO
open Nodes
open Utils

module Rendering =
    [<RequireQualifiedAccess>]
    type NodeRelativeLocation =
        | left of int64
        | right of int64
        | above of int64
        | below of int64

        member this.loc =
            match this with
            | left (_) -> "left"
            | right (_) -> "right"
            | above (_) -> "above"
            | below (_) -> "below"

        member this.dist =
            match this with
            | left (x)
            | right (x) -> @$"{x}\wnodedistance"
            | above (x)
            | below (x) -> @$"{x}\nodedistance"


    let stringifyLoc (loc: NodeRelativeLocation list) =
        match loc with
        | [ a ] -> $"{a.loc}={a.dist} of "
        | [ a; b ] -> $"{a.loc} {b.loc}={a.dist} and {b.dist} of "
        | _ -> failwith "more than one location is not supported"

    let location (w: TextWriter) (l: NodeRelativeLocation list) (relativeId: uint64) =
        w.Write(stringifyLoc l)
        w.Write("n{0}", relativeId)

    type NodeWriteInfo =
        { Id: uint64
          Text: string
          TikzType: string
          Location: Option<NodeRelativeLocation list * uint64> }

    let writeNode (w: TextWriter) info =
        w.Write $@"\node (n{info.Id}) [{info.TikzType}"

        match info.Location with
        | Some(loc, rel) ->
            w.Write ", "
            location w loc rel
        | None -> ()

        w.WriteLine $"] {{{info.Text}}};"

    let constructInfo (node: Node) location rel =
        { Id = node.Id
          Location = location |> Option.map (fun l -> (l, rel))
          Text = $"{node.Text} ({node.Id}) {node.LeftWidth} L {node.TreeDepth} R {node.RightWidth}"
          TikzType = nodeTypeTikz node.Type }

    let addLine (writer: TextWriter) src dest =
        writer.WriteLine $"\draw [line] (n{src}) -- (n{dest});"

    type Connection =
        | Line
        | Arrow
        | DotArrow

    type ArrowShape =
        | Straight
        | LeftDown
        | UpRight

    let connectionRepr =
        function
        | Line -> "line"
        | Arrow -> "arrow"
        | DotArrow -> "dothead"

    let arrowShapeRepr =
        function
        | Straight -> "--"
        | LeftDown -> "-|"
        | UpRight -> "|-"

    let inline addConnection (w: TextWriter) conn shape (src: Node) (dst: Node option) =
        Option.map
            (fun (dst: Node) ->
                w.WriteLine $"\draw [{connectionRepr conn}] (n{src.Id}) {arrowShapeRepr shape} (n{dst.Id});")
            dst

    let inline place loc (par: Node) = (loc, par.Id)

    let rec serializeNode (writer: TextWriter) n location par =
        let below x = Some [ NodeRelativeLocation.below x ]

        let belowRight y x =
            Some [ NodeRelativeLocation.below y; NodeRelativeLocation.right x ]

        let belowLeft y x =
            Some [ NodeRelativeLocation.below y; NodeRelativeLocation.left x ]

        match n with
        | None -> None
        | Some n ->
            // Write self
            constructInfo n location par |> writeNode writer

            match n.Type with
            | Terminal cons
            | Io cons
            | Process cons ->
                let res = serializeNode writer cons (below 1) n.Id
                Option.map (fun (next: Node) -> addLine writer n.Id next.Id) cons |> ignore
                Option.orElse cons res
            | Decision(l, r, cons) ->
                let leftShift = Option.map getRightWidth l -? 0L
                let rightShift = Option.map getLeftWidth r -? 0L + 1L
                let leftBottom = serializeNode writer l (belowLeft 1 leftShift) n.Id
                let rightBottom = serializeNode writer r (belowRight 1 rightShift) n.Id
                addConnection writer Arrow Straight n l |> ignore
                addConnection writer Arrow LeftDown n r |> ignore

                // cons must be placed under the longest subtree
                // TODO: place by grid or traverse the tree
                // Does this only calculates branchBottom? treedepth must be known?
                let branchBottom, x =
                    match leftBottom, rightBottom with
                    | Some(l), Some(r) ->
                        if l.TreeDepth > r.TreeDepth then
                            leftBottom, (below (l.TreeDepth + 1L), n.Id)
                        else
                            rightBottom, (below (r.TreeDepth + 1L), n.Id)
                    | None, Some(r) -> leftBottom, (below (r.TreeDepth + 1L), n.Id)
                    | Some(l), None -> rightBottom, (below (l.TreeDepth + 1L), n.Id)
                    | None, None -> None, (below 1, n.Id)

                let consBottom =
                    uncurry
                        (serializeNode writer cons)
                        (below (Option.map ((-) n.TreeDepth << getDepth) cons -? 0L + 1L), n.Id)

                // TODO: draw from the lowest node in the tree!
                Option.map (fun src -> addConnection writer Arrow Straight src cons) l |> ignore
                Option.map (fun src -> addConnection writer Arrow Straight src cons) r |> ignore
                Option.orElse branchBottom consBottom
