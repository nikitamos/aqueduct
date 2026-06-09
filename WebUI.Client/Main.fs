module WebUI.Client.Main

open System
open Elmish
open Bolero
open Bolero.Html
open Bolero.Remoting
open Bolero.Remoting.Client
open Bolero.Templating.Client

/// The Elmish application's model.
type Model = { x: int }

and Book =
    { title: string
      author: string
      publishDate: DateTime
      isbn: string }

let initModel = { x = 3 }

/// The Elmish application's update messages.
type Message = | Nothing

let update message model =
    match message with
    | Nothing -> model, Cmd.none

/// Connects the routing system to the Elmish application.
// let router = Router.infer SetPage (fun model -> model.page)

type FlowchartPreview = Template<"wwwroot/flowchart.html">


let view model dispatch = FlowchartPreview().Elt()

type MyApp() =
    inherit ProgramComponent<Model, Message>()

    override _.CssScope = CssScopes.MyApp

    override this.Program =
        Program.mkProgram (fun _ -> initModel, Cmd.none) update view
#if DEBUG
        |> Program.withHotReload
#endif
