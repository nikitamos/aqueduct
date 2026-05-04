namespace FlowchartRecorder

open Utils

module Nodes =
    type NodeId = uint64

    type JumpTarget =
        | ForwardAfter of NodeId
        | ForwardBefore of NodeId
        | BackwardBefore of NodeId
        | BackwardAfter of NodeId

    type NodeType =
        | Terminal of Node Option
        | Io of Node Option
        | Process of Node Option
        | Decision of Node Option * Node Option * Node // Left * Right * Reconcile
        | AuxNone of string
        | AuxReturn of Node
        | Jump of Node Option * JumpTarget
        | PreconditionLoop of Node * Node Option // Body * Cons
        | PostconditionLoop of Node * Node Option // Body * Cons

    and Node =
        { Id: NodeId
          Text: string
          Type: NodeType
          RightWidth: int64
          LeftWidth: int64
          TreeDepth: int64 }

        static member stub: Node =
            { Id = 0UL
              Text = ""
              Type = AuxNone ""
              RightWidth = 0
              LeftWidth = 0
              TreeDepth = 0 }

    let nodeTypeTikz =
        function
        | Terminal _ -> "term"
        | Io _ -> "io"
        | Process _ -> "instr"
        | PreconditionLoop _
        | PostconditionLoop _
        | Decision _ -> "decision"
        | AuxNone _
        | AuxReturn _ -> ""
        | _ -> failwith "type is not present in tikz."

    let auxId = (+) (0x01UL <<< 63)

    let getLeftWidth x = x.LeftWidth
    let getRightWidth x = x.RightWidth
    let getFullWidth x = x.RightWidth + x.LeftWidth + 1L
    let getDepth x = x.TreeDepth

    let inline internal updateCons node cons =
        System.Console.WriteLine $"updateCons {node.Id}"
        let inline composeAddition f = flip ((+) << f)
        let inline consAddAcc f = accOrDefault cons (composeAddition f)

        match node.Type with
        | Terminal _ ->
            { node with
                Type = Terminal cons
                LeftWidth = consAddAcc getLeftWidth 0L
                RightWidth = consAddAcc getRightWidth 0L
                TreeDepth = consAddAcc getDepth 1L }
        | Io _ ->
            { node with
                Type = Io cons
                LeftWidth = consAddAcc getLeftWidth 0L
                RightWidth = consAddAcc getRightWidth 0L
                TreeDepth = consAddAcc getDepth 1L }
        | Process _ ->
            { node with
                Type = Process cons
                LeftWidth = consAddAcc getLeftWidth 0L
                RightWidth = consAddAcc getRightWidth 0L
                TreeDepth = consAddAcc getDepth 1L }
        | PreconditionLoop(body, hasCons) ->
            let cons = Option.orElse hasCons cons
            System.Console.WriteLine($"body: {body.LeftWidth} L {body.TreeDepth} R {body.RightWidth}")
            if cons.IsSome then
                let c = cons.Value
                System.Console.WriteLine($"cons: {c.LeftWidth} L {c.TreeDepth} R {c.RightWidth}")
            let r = 
                { node with
                    Type = PreconditionLoop(body, cons)
                    LeftWidth = consAddAcc getLeftWidth 1L |> max <| body.LeftWidth + 1L
                    RightWidth = consAddAcc getRightWidth 1L |> max <| body.RightWidth + 1L
                    TreeDepth = 1L + consAddAcc getDepth body.TreeDepth }
            r
        | PostconditionLoop(body, hasCons) ->
            let cons = Option.orElse hasCons cons

            { node with
                Type = PostconditionLoop(body, cons)
                LeftWidth = consAddAcc getLeftWidth 1L |> max <| body.LeftWidth + 1L
                // One extra allocated lane for the right subtree may be left empty (?) if there
                // are no break operators in the loop body
                RightWidth = consAddAcc getRightWidth 1L |> max <| body.RightWidth + 1L
                TreeDepth = consAddAcc getDepth body.TreeDepth }
        | Decision(l, r, hasCons) ->
            let maxProperDepth =
                1L + max (Option.map getDepth l -? 0L) (Option.map getDepth r -? 0L)

            let cons = cons -? hasCons

            { node with
                Type = Decision(l, r, cons)
                LeftWidth = consAddAcc getLeftWidth 0L |> max <| Option.map getFullWidth l -? 0L
                RightWidth =
                    consAddAcc getRightWidth 1L |> max
                    <| accOrDefault r (composeAddition getFullWidth) 1L - 1L
                // If no continuation, increase depth to insert an auxiliary reconcile node
                TreeDepth = consAddAcc getDepth maxProperDepth }
        | AuxNone _
        | AuxReturn _
        | Jump(_, _) ->
            System.Console.WriteLine($"warn: updateCons called on node without cons ({node})")
            node

    let rec nodeCons next prev =
        let mutable newCont = None
        System.Console.WriteLine($"nodeCons {prev.Id}->{next.Id}")

        match prev.Type with
        | Terminal cons -> updateCons prev <| traverseToEnd next cons
        | Io cons -> updateCons prev <| traverseToEnd next cons
        | Process cons -> updateCons prev <| traverseToEnd next cons
        | Decision(l, r, { Type = AuxNone(_) }) -> updateCons prev (Some(next))
        | Decision(l, r, conv) -> updateCons prev <| traverseToEnd next (Some conv)
        | PreconditionLoop(body, cons) -> updateCons prev <| traverseToEnd next cons
        | _ -> failwith "unable to continue non-unary node"

    // if cons is Some(cons2)
    and traverseToEnd next cons =
        Option.map (flip nodeCons next) cons +? next
