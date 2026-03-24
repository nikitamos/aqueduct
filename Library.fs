namespace FlowchartRecorder

open System.IO

type SystemList<'a> = System.Collections.Generic.List<'a>

module Say =
    let uncurry f (a, b) = f a b
    let curry f a b = f (a, b)
    let flip f a b = f b a

    type NodeType =
        | Terminal of Node Option
        | Io of Node Option
        | Process of Node Option
        | Decision of Node * Node * Node Option // Left * Right * Converge
        | DoWhile of Node * Node Option // Begin * Cons
        | Binary of Node * Node
        | AuxReturn of Node * Node

    and Node =
        { Id: uint64
          Text: string
          Type: NodeType }

    let nodeTypeTikz =
        function
        | Terminal _ -> "term"
        | Io _ -> "io"
        | Process _ -> "instr"
        | Decision _ -> "decision"
        | _ -> failwith "type is not present in tikz."

    let (+?) opt dflt = Option.orElse (Some dflt) opt

    let rec nodeCons next prev =
        match prev.Type with
        | Terminal cons ->
            { prev with
                Type = Terminal(traverseToEnd next cons) }
        | Io cons ->
            { prev with
                Type = Io(traverseToEnd next cons) }
        | Process cons ->
            { prev with
                Type = Process(traverseToEnd next cons) }
        | Decision(l, r, conv) ->
            { prev with
                Type = Decision(l, r, traverseToEnd next conv) }
        | _ -> failwith "unable to continue non-unary node"

    // if cons is Some(cons2)
    and traverseToEnd next cons =
        Option.map (flip nodeCons next) cons +? next

    // [<System.Flags>]
    type NodeRelativeLocation =
        | Left = 1
        | Right = 2
        | Above = 4
        | Below = 8

    let location (w: TextWriter) (l: NodeRelativeLocation seq) relativeId =
        w.Write(System.String.Join(" ", l))
        w.Write $"=of n{relativeId}"

    type NodeWriteInfo =
        { Id: uint64
          Text: string
          TikzType: string
          Location: Option<NodeRelativeLocation seq * uint64> }

    let writeNode (w: TextWriter) info =
        w.Write $@"\node (n{info.Id}) [{info.TikzType}"

        match info.Location with
        | Some(loc, rel) ->
            w.Write ", "
            location w loc rel
        | None -> ()

        w.WriteLine $"] {info.Text};"

    let constructInfo (node: Node) location rel =
        { Id = node.Id
          Location = location |> Option.map (fun l -> (l, rel))
          Text = node.Text
          TikzType = nodeTypeTikz node.Type }

    let addLine (writer: TextWriter) src dest =
        writer.WriteLine $"\draw [line] (n{src}) -- (n{dest});"

    let rec serializeNode (writer: TextWriter) n location par =
        // Write self
        constructInfo n location par |> writeNode writer

        match n.Type with
        | Terminal cons
        | Io cons
        | Process cons ->
            match cons with
            | Some(next) ->
                serializeNode writer next (Some [ NodeRelativeLocation.Below ]) n.Id
                addLine writer n.Id next.Id
            | _ -> ()


    type public FlowchartRecorder() =
        class
            let mutable nodes = List<Node>.Empty
            static let mutable lastId = 0UL

            static let nextId () =
                lastId <- lastId + 1UL
                lastId - 1UL

            let AddNode ty id text =
                nodes <- list.Cons({ Id = id; Text = text; Type = ty }, nodes)

            let wmap (x: Node) (y: Node) =
                System.Console.WriteLine($"{x.Id} {y.Id} {x.Text} {y.Text}")
                nodeCons x y

            member _.Collapse = List.reduce (wmap) nodes
            member _.AddProcess = AddNode (Process None) (nextId ())
            member _.AddIo = AddNode (Io None) (nextId ())
            member _.AddTerminal = AddNode (Terminal None) (nextId ())

            member _.AddDecision (l: FlowchartRecorder) (r: FlowchartRecorder) =
                AddNode (Decision(l.Collapse, r.Collapse, None)) (nextId ())

        // member _.Serialize () =


        end
