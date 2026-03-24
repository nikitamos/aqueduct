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
          TreeDepth: uint64 }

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
    let getFullWidth x = x.RightWidth - x.LeftWidth + 1L
    let getDepth x = x.TreeDepth

    let inline updateCons node cons =
        match node.Type with
        | Terminal _ ->
            { node with
                Type = Terminal cons
                LeftWidth = Option.map (fun x -> x.LeftWidth) cons -? 0L
                RightWidth = Option.map (fun x -> x.RightWidth) cons -? 0L
                TreeDepth = Option.map ((+) 1UL << getDepth) cons -? 1UL }
        | Io _ ->
            { node with
                Type = Io cons
                LeftWidth = Option.map (fun x -> x.LeftWidth) cons -? 0L
                RightWidth = Option.map (fun x -> x.RightWidth) cons -? 0L
                TreeDepth = Option.map ((+) 1UL << getDepth) cons -? 1UL }
        | Process _ ->
            { node with
                Type = Process cons
                LeftWidth = Option.map (fun x -> x.LeftWidth) cons -? 0L
                RightWidth = Option.map (fun x -> x.RightWidth) cons -? 0L
                TreeDepth = Option.map ((+) 1UL << getDepth) cons -? 1UL }
        | Decision(l, r, _) ->
            let maxProperDepth =
                1UL + max (Option.map getDepth l -? 0UL) (Option.map getDepth r -? 0UL)

            { node with
                Type = Decision(l, r, cons) // TODO: fix depth calculation
                LeftWidth = Option.map (fun x -> x.LeftWidth) cons -? 0L
                RightWidth = Option.map (fun x -> x.RightWidth + 1L) cons -? 1L
                TreeDepth = Option.map ((+) maxProperDepth << getDepth) cons -? maxProperDepth }

    let rec nodeCons next prev =
        let mutable newCont = None

        match prev.Type with
        | Terminal cons ->
            newCont <- traverseToEnd next cons
            { prev with Type = Terminal(newCont) }
        | Io cons ->
            newCont <- traverseToEnd next cons
            { prev with Type = Io(newCont) }
        | Process cons ->
            newCont <- traverseToEnd next cons
            { prev with Type = Process(newCont) }
        | Decision(l, r, conv) ->
            let newCont = traverseToEnd next conv

            { prev with
                Type = Decision(l, r, newCont)
                RightWidth = newCont.Value.RightWidth + 1L } // TODO: proper map
        | _ -> failwith "unable to continue non-unary node"

    // if cons is Some(cons2)
    and traverseToEnd next cons =
        Option.map (flip nodeCons next) cons +? next

    // [<System.Flags>]
    type NodeRelativeLocation =
        | left = 1
        | right = 2
        | above = 4
        | below = 8

    let location (w: TextWriter) (l: NodeRelativeLocation seq) relativeId =
        w.Write(System.String.Join(" ", l))
        w.Write $"=of n{relativeId}"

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
    let inline place loc (par: Node) =
        (loc, par.Id)

    let rec serializeNode (writer: TextWriter) n location par =
        let below = Some [NodeRelativeLocation.below]
        let belowRight = Some [ NodeRelativeLocation.below; NodeRelativeLocation.right ]
        let belowLeft = Some [NodeRelativeLocation.below; NodeRelativeLocation.left]
        match n with
        | None -> ()
        | Some n ->
            // Write self
            constructInfo n location par |> writeNode writer

            match n.Type with
            | Terminal cons
            | Io cons
            | Process cons ->
                serializeNode writer cons below n.Id
                Option.map (fun (next: Node) -> addLine writer n.Id next.Id) cons |> ignore
            | Decision(l, r, cons) ->
                let leftShift = Option.map getRightWidth l -? 0L
                let rightShift = Option.map getLeftWidth r -? 0L + 1L
                serializeNode writer l  below n.Id
                serializeNode writer r belowRight n.Id
                addConnection writer Arrow Straight n l |> ignore
                addConnection writer Arrow LeftDown n r |> ignore

                // cons must be placed under the longest subtree
                // TODO: place by grid or traverse the tree
                uncurry (serializeNode writer cons) <| 
                match l, r with
                | Some(l), Some(r) -> if l.TreeDepth > r.TreeDepth then below, l.Id else belowLeft, r.Id
                | None, Some(r) -> belowLeft, r.Id
                | Some(l), None -> below, l.Id
                | None, None -> below, n.Id

                // TODO: draw from the lowest node in the tree!
                addConnection writer Arrow Straight n cons |> ignore
                ()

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
                      TreeDepth = 1UL },
                    nodes
                )

        let wmap (x: Node) (y: Node) =
            System.Console.WriteLine($"{x.Id} {y.Id} {x.Text} {y.Text}")
            nodeCons x y

        member _.Collapse =
            try
                List.reduce (wmap) nodes |> Some
            with :? System.ArgumentException ->
                None

        member _.AddProcess = AddNode (Process None) (nextId ())
        member _.AddIo = AddNode (Io None) (nextId ())
        member _.AddTerminal = AddNode (Terminal None) (nextId ())

        member _.AddDecision (l: FlowchartRecorder) (r: FlowchartRecorder) =
            AddNode (Decision(l.Collapse, r.Collapse, None)) (nextId ())

    // member _.Serialize () =


    end
