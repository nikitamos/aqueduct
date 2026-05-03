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

        let CreateNode (ty: NodeType) (id: uint64) (text: string) : Node =
            { Id = id
              Text = text
              Type = ty
              LeftWidth = 0L
              RightWidth = 0L
              TreeDepth = 1L }

        let AddCreatedNode newNode = nodes <- list.Cons(newNode, nodes)

        // TODO: Interlocked or something like context for each separate flowchart
        member internal _.nextId() =
            lastId <- lastId + 1UL
            lastId - 1UL

        member internal _.AddNode (ty: NodeType) (id: uint64) (text: string) = AddCreatedNode <| CreateNode ty id text

        member _.Collapse =
            try
                List.reduce nodeCons nodes |> Some
            with :? System.ArgumentException ->
                System.Console.Error.WriteLine("ERROR REDUCING!")
                None

        member this.AddProcess text =
            // lastNode is "prev", added node is "next"
            this.AddNode (Process lastNode) (this.nextId ()) text
            this

        member this.AddIo text =
            this.AddNode (Io None) (this.nextId ()) text
            this

        member this.AddTerminal text =
            this.AddNode (Terminal None) (this.nextId ()) text
            this

        member this.AddDecision (l: FlowchartRecorder) (r: FlowchartRecorder) text =
            CreateNode (Decision(l.Collapse, r.Collapse, CreateNode (AuxNone "") (this.nextId ()) "")) (this.nextId ()) text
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

    end

type public LoopRecorder(text: string) =
    class
        inherit FlowchartRecorder()
        let text = text
        member this.loopConditionId = this.nextId()
        member this.auxEndId = auxId this.loopConditionId
        
        member this.AddBreak = this.AddNode (Jump(None, ForwardAfter(this.auxEndId))) (this.nextId ()) ""
        // member this.AddContinue = this.AddNode (Jump(None, Befor))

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
