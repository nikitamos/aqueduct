namespace FlowchartRecorder

open System.IO
open Utils
open Nodes
open Rendering

type internal InvariantStreamWriter(s: Stream) =
    class
        inherit StreamWriter(s)

        override _.FormatProvider: System.IFormatProvider =
            System.Globalization.CultureInfo.InvariantCulture
    end

type public FlowchartRecorder() =
    class
        let mutable nodes = List<Node>.Empty
        let mutable lastNode = None
        static let mutable lastId = 0UL

        // TODO: Interlocked or something like context for each separate flowchart
        static let nextId () =
            lastId <- lastId + 1UL
            lastId - 1UL

        let CreateNode (ty: NodeType) (id: uint64) (text: string) : Node =
            { Id = id
              Text = text
              Type = ty
              LeftWidth = 0L
              RightWidth = 0L
              TreeDepth = 1L }

        let AddCreatedNode newNode = nodes <- list.Cons(newNode, nodes)
        let AddNode (ty: NodeType) (id: uint64) (text: string) = AddCreatedNode <| CreateNode ty id text

        member _.Collapse =
            try
                List.reduce nodeCons nodes |> Some
            with :? System.ArgumentException ->
                System.Console.Error.WriteLine("ERROR REDUCING!")
                None

        member this.AddProcess text =
            // lastNode is "prev", added node is "next"
            AddNode (Process lastNode) (nextId ()) text
            this

        member this.AddIo text =
            AddNode (Io None) (nextId ()) text
            this

        member this.AddTerminal text =
            AddNode (Terminal None) (nextId ()) text
            this

        member this.AddDecision (l: FlowchartRecorder) (r: FlowchartRecorder) text =
            CreateNode (Decision(l.Collapse, r.Collapse, CreateNode (AuxEnd "") (nextId ()) "")) (nextId ()) text
            |> flip updateCons None
            |> AddCreatedNode

            this

        member this.Serialize(s: Stream) =
            let writer = new InvariantStreamWriter(s)

            writer.WriteLine TexConstants.PREFIX
            serializeNode writer this.Collapse None 0UL |> ignore
            writer.WriteLine TexConstants.POSTFIX
            writer.Dispose()
            ()

    // member _.Serialize () =


    end

module FlowchartOperators =
    /// Adds *Decision* block to the flowchart.
    let (=<|>) (re: FlowchartRecorder) fn =
        let left = FlowchartRecorder()
        let right = FlowchartRecorder()
        fn left right |> fun (text, l, r) -> re.AddDecision l r text

    /// Adds *IO* block to the flowchart
    let (=//) (re: FlowchartRecorder) = re.AddIo
    /// Adds *Process* block to the flowchart
    let (=||) (re: FlowchartRecorder) = re.AddProcess
    /// Adds *Terminal* block to the flowchart
    let (=@) (re: FlowchartRecorder) = re.AddTerminal
