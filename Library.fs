namespace FlowchartRecorder

open System.IO

type SystemList<'a> = System.Collections.Generic.List<'a>

module Flowcharts =
    let uncurry f (a, b) = f a b
    let curry f a b = f (a, b)
    let flip f a b = f b a
    let shift3 f a b c = f c a b

    type NodeType =
        | Terminal of Node Option
        | Io of Node Option
        | Process of Node Option
        | Decision of Node Option * Node Option * Node Option // Left * Right * Converge
        | DoWhile of Node * Node Option // Begin * Cons
        | Binary of Node * Node
        | AuxReturn of Node

    and Node =
        { Id: uint64
          Text: string
          Type: NodeType
          RightWidth: int64
          LeftWidth: int64
          TreeDepth: int64 }

    let nodeTypeTikz =
        function
        | Terminal _ -> "term"
        | Io _ -> "io"
        | Process _ -> "instr"
        | Decision _ -> "decision"
        | _ -> failwith "type is not present in tikz."

    let (+?) opt dflt = Option.orElse (Some dflt) opt
    let (-?) opt dflt = Option.defaultValue dflt opt
    let getLeftWidth x = x.LeftWidth
    let getRightWidth x = x.RightWidth
    let getFullWidth x = x.RightWidth + x.LeftWidth + 1L
    let getDepth x = x.TreeDepth

    let inline updateCons node cons =
        System.Console.WriteLine $"updateCons {node.Id}"
        match node.Type with
        | Terminal _ ->
            { node with
                Type = Terminal cons
                LeftWidth = Option.map (fun x -> x.LeftWidth) cons -? 0L
                RightWidth = Option.map (fun x -> x.RightWidth) cons -? 0L
                TreeDepth = Option.map ((+) 1L << getDepth) cons -? 1L }
        | Io _ ->
            { node with
                Type = Io cons
                LeftWidth = Option.map (fun x -> x.LeftWidth) cons -? 0L
                RightWidth = Option.map (fun x -> x.RightWidth) cons -? 0L
                TreeDepth = Option.map ((+) 1L << getDepth) cons -? 1L }
        | Process _ ->
            { node with
                Type = Process cons
                LeftWidth = Option.map (fun x -> x.LeftWidth) cons -? 0L
                RightWidth = Option.map (fun x -> x.RightWidth) cons -? 0L
                TreeDepth = Option.map ((+) 1L << getDepth) cons -? 1L }
        | Decision(l, r, _) ->
            let maxProperDepth =
                1L + max (Option.map getDepth l -? 0L) (Option.map getDepth r -? 0L)
            System.Console.WriteLine(maxProperDepth)


            { node with
                Type = Decision(l, r, cons) // TODO: fix depth calculation; include left and right trees to the depth calculation
                LeftWidth = Option.map getLeftWidth cons -? 0L |> max <| Option.map getFullWidth l -? 0L
                RightWidth =
                    (Option.map (fun x -> x.RightWidth + 1L) cons -? 1L) |> max
                    <| (Option.map getFullWidth r -? 0L + 1L)
                TreeDepth = Option.map ((+) maxProperDepth << getDepth) cons -? maxProperDepth }

    let rec nodeCons next prev =
        let mutable newCont = None

        match prev.Type with
        | Terminal cons -> updateCons prev <| traverseToEnd next cons
        // { prev with Type = Terminal(newCont) }
        | Io cons -> updateCons prev <| traverseToEnd next cons
        // newCont <- traverseToEnd next cons
        // { prev with Type = Io(newCont) }
        | Process cons -> updateCons prev <| traverseToEnd next cons
        // newCont <- traverseToEnd next cons
        // { prev with Type = Process(newCont) }
        | Decision(l, r, conv) -> updateCons prev <| traverseToEnd next conv
        // let newCont = traverseToEnd next conv

        // { prev with
        //     Type = Decision(l, r, newCont)
        //     RightWidth = newCont.Value.RightWidth + 1L } // TODO: proper map
        | _ -> failwith "unable to continue non-unary node"

    // if cons is Some(cons2)
    and traverseToEnd next cons =
        Option.map (flip nodeCons next) cons +? next

    // [<System.Flags>]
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
          Text = node.Text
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

open Flowcharts

type public FlowchartRecorder() =
    class
        let mutable nodes = List<Node>.Empty
        static let mutable lastId = 0UL

        static let nextId () =
            lastId <- lastId + 1UL
            lastId - 1UL

        let AddNode (ty: NodeType) (id: uint64) (text: string) =
            nodes <-
                list.Cons(
                    { Id = id
                      Text = text
                      Type = ty
                      LeftWidth = 0L
                      RightWidth = 0L
                      TreeDepth = 1L },
                    nodes
                )
        let wmap x y =
            let r = nodeCons x y
            System.Console.WriteLine($"wmap: {x.Id} {y.Id}")
            r

        member _.Collapse =
            try
                List.reduce wmap nodes |> Some
            with :? System.ArgumentException ->
                System.Console.Error.WriteLine("ERROR REDUCING!")
                None

        member this.AddProcess text =
            AddNode (Process None) (nextId ()) text
            this
        member this.AddIo text =
            AddNode (Io None) (nextId ()) text
            this
        member this.AddTerminal text =
            AddNode (Terminal None) (nextId ()) text
            this

        member this.AddDecision (l: FlowchartRecorder) (r: FlowchartRecorder) text =
            AddNode (Decision(l.Collapse, r.Collapse, None)) (nextId ()) text
            this

        member this.Serialize(writer: TextWriter) =
            serializeNode writer (this.Collapse) None 0UL

    // member _.Serialize () =


    end
