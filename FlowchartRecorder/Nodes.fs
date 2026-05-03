namespace FlowchartRecorder

open Utils

module Nodes =
    type NodeId = uint64

    type JmpTarget =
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
        | DoWhile of Node * Node Option // Begin * Cons
        | Binary of Node * Node
        | AuxReturn of Node
        | Jump of Node Option * JmpTarget
        | PreconditionLoop of Node  // Body
        | PostconditionLoop of Node // Body

    and Node =
        { Id: NodeId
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
        | AuxNone _
        | AuxReturn _ -> ""
        | _ -> failwith "type is not present in tikz."

    let auxId = (+) (0x01UL <<< 63)

    let getLeftWidth x = x.LeftWidth
    let getRightWidth x = x.RightWidth
    let getFullWidth x = x.RightWidth + x.LeftWidth + 1L
    let getDepth x = x.TreeDepth

    // FIXME: don't add AuxEnd to the branch if cons is present!
    let inline internal updateCons node cons =
        System.Console.WriteLine $"updateCons {node.Id}"
        let inline composeAddition f = flip ((+) << f)
        let inline consAddAcc f = accOrDefault cons (composeAddition f)

        match node.Type with
        | Terminal _ ->
            { node with
                Type = Terminal cons
                LeftWidth = consAddAcc getLeftWidth 0L //Option.map getLeftWidth cons -? 0L
                RightWidth = consAddAcc getRightWidth 0L
                TreeDepth = consAddAcc getDepth 1L }
        | Io _ ->
            { node with
                Type = Io cons
                LeftWidth = consAddAcc getLeftWidth 0L //Option.map getLeftWidth cons -? 0L
                RightWidth = consAddAcc getRightWidth 0L
                TreeDepth = consAddAcc getDepth 1L }
        | Process _ ->
            { node with
                Type = Process cons
                LeftWidth = consAddAcc getLeftWidth 0L //Option.map getLeftWidth cons -? 0L
                RightWidth = consAddAcc getRightWidth 0L
                TreeDepth = consAddAcc getDepth 1L }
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

    let rec nodeCons next prev =
        let mutable newCont = None
        System.Console.WriteLine($"nodeCons {prev.Id}->{next.Id}")

        match prev.Type with
        | Terminal cons -> updateCons prev <| traverseToEnd next cons
        | Io cons -> updateCons prev <| traverseToEnd next cons
        | Process cons -> updateCons prev <| traverseToEnd next cons
        | Decision(l, r, {Type = AuxNone(_)}) -> updateCons prev (Some(next))
        | Decision(l, r, conv) -> updateCons prev <| traverseToEnd next (Some conv)

        | _ -> failwith "unable to continue non-unary node"

    // if cons is Some(cons2)
    and traverseToEnd next cons =
        Option.map (flip nodeCons next) cons +? next
