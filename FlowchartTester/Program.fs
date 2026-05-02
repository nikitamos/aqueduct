open FlowchartRecorder
open FlowchartRecorder.FlowchartOperators

let flowchart = new FlowchartRecorder()

flowchart =@ "start" =// "read a" =// "read b" =|| "c = a + b " =// "print c"
=<|> fun l r ->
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
    =// "I know the Moon, and this is an alien city",
    r =// "ordinary boring day" =|| "much more useful calculations"
=@ "end"
|> ignore

using (System.IO.File.Create "flowchart.tex")
<| fun w -> flowchart.Serialize w |> ignore
