open FlowchartRecorder
open FlowchartRecorder.FlowchartOperators

let flowchart = new FlowchartRecorder()

flowchart =@ "start" =// "read a" =// "read b" =|| "c = a + b " =// "print c"
=<|> (fun l r ->
    "is Moon full today?",
    l =|| "fetch weather forecast" //=|| "second action"
    =<|> (fun l r ->
        "is today Friday 13?",
        (l
         =<|> fun l r ->
             "is unix?",
             l =|| "sudo rm -rf /*",
             r =|| """Remove-Item \\-Path "C:\\Windows\\System32\\*"" -Recurse -Force""")
        =// "nothing happened",
        r =<|> fun l r -> "sum?", l, r)
    =// "8-8-8-2",
    r =// "ordinary boring day" =|| "much more useful calculations")
=|| "31 + 32"
=@ "end"
|> ignore

let rec2 = new FlowchartRecorder() =@ "'MiracleSort'" =// "read array"

let loop =
    (new LoopRecorder("is array sorted?", LoopKind.Precondition, flowchart)).AddProcess("shuffle array")
    =<|> (fun l r ->
        "is unix?", l =|| "sudo rm -rf /*", r =|| """Remove-Item \\-Path "C:\\Windows\\System32\\*"" -Recurse -Force""")
    :?> LoopRecorder

using (System.IO.File.Create "flowchart.tex")
<| fun w -> (rec2.AddLoop(loop)).Serialize w |> ignore
