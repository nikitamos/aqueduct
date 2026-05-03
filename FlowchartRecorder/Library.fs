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

type LoopKind =
    | Precondition = 0
    | Postcondition = 1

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

        abstract member Collapse: Node option

        default self.Collapse =
            try
                List.reduce nodeCons nodes |> Some
            with :? System.ArgumentException as e ->
                System.Console.Error.WriteLine($"ERROR REDUCING: {e}!")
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
            CreateNode
                (Decision(l.Collapse, r.Collapse, CreateNode (AuxNone "") (this.nextId ()) ""))
                (this.nextId ())
                text
            |> flip updateCons None
            |> AddCreatedNode

            this
        member this.AddLoop (l: LoopRecorder) =
            Option.map AddCreatedNode l.Collapse |> ignore
            this

        member this.Serialize(s: Stream) =
            let writer = new InvariantStreamWriter(s)

            writer.WriteLine TexConstants.PREFIX
            serializeNode writer this.Collapse None 0UL |> ignore
            writer.WriteLine TexConstants.POSTFIX
            writer.Dispose()
            ()

    end
and public LoopRecorder(text: string, kind: LoopKind, cons: FlowchartRecorder) =
    class
        inherit FlowchartRecorder()
        member this.text: string = text
        member this.loopConditionId = this.nextId ()
        member this.auxBodyEndId = auxId this.loopConditionId

        member this.breakTarget: JumpTarget =
            if kind = LoopKind.Precondition then
                BackwardAfter this.auxBodyEndId
            else
                ForwardBefore this.loopConditionId

        member this.continueTarget: JumpTarget =
            if kind = LoopKind.Precondition then
                BackwardAfter this.auxBodyEndId
            else
                ForwardBefore this.loopConditionId

        member this.prototype =
            { Id = this.loopConditionId
              Text = this.text
              // todo: insert aux cons? or should it be done by renderer?
              Type = PreconditionLoop(Node.stub, None)
              RightWidth = 0
              LeftWidth = 0
              TreeDepth = 0 }

        member this.AddBreak =
            this.AddNode (Jump(None, this.breakTarget)) (this.nextId ()) "break"

        member this.AddContinue =
            this.AddNode (Jump(None, this.continueTarget)) (this.nextId ()) "continue"

        override this.Collapse: Node option =
            this.AddNode (AuxNone "") (this.auxBodyEndId) ""
            let body = base.Collapse
            { this.prototype with
                Type = PreconditionLoop(Option.get body, cons.Collapse) }
            |> Some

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
