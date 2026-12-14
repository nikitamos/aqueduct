use std::rc::Rc;

use aqueduct::nodes::Node;
use leptos::{
    html::Textarea,
    prelude::*,
};


mod gap_buffer;

const SAMPLE: &str = r#"term "start"
io "x"
do "y"

if "??" {
  do "z"
  io "w"
} else {
  do "8"
}
term "end"
"#;

/// Result of processing the editor buffer.
///
/// This mirrors the document lifecycle from the lab 1 state diagram and is
/// kept separate from the UI so that the transitions can be tested without a
/// browser.
#[derive(Debug)]
pub enum SourceEvaluation {
    /// Source parsed and produced at least one block.
    Flowchart(Rc<Node>),
    /// Source parsed successfully, but the flowchart has no blocks.
    Empty,
    /// Source could not be parsed; contains a human-readable message.
    Error(String),
}

/// Parses and records editor source without touching any signals.
pub fn evaluate_source(source: &str) -> SourceEvaluation {
    match fistula::parse_string(source) {
        Ok(ast) => match fistula::record_ast(ast).collect_to_node() {
            Some(root) => SourceEvaluation::Flowchart(root),
            None => SourceEvaluation::Empty,
        },
        Err(error) => SourceEvaluation::Error(error.to_string()),
    }
}

#[component]
pub fn Editor(
    errors: WriteSignal<String>,
    flowchart: WriteSignal<Option<Rc<Node>>, LocalStorage>
) -> impl IntoView {
    let input_text: NodeRef<Textarea> = NodeRef::new();
    let recompute_str = move |source: &str| match evaluate_source(source) {
        SourceEvaluation::Flowchart(root) => {
            *errors.write() = String::new();
            *flowchart.write() = Some(root);
        }
        SourceEvaluation::Empty => {
            *errors.write() = "empty flowchart".to_string();
            *flowchart.write() = None;
        }
        SourceEvaluation::Error(message) => *errors.write() = message,
    };
    // The editor is initialized with SAMPLE, so the preview must be
    // initialized from the same source instead of staying blank until the
    // first input event.
    recompute_str(SAMPLE);
    // let mut recompute_str2 = recompute_str.clone();
    // let recompute = move |_ev| {
    //     let source = input_text.get().expect("textarea must be mounted").value();
    //     recompute_str2(&source);
    // };

    let (line_count, set_line_count) = signal(SAMPLE.lines().count().max(1));

    let update_line_counter = move |_ev| {
        let text = input_text
            .get()
            .expect("text input must be mounted")
            .value();
        *set_line_count.write() = text.lines().count().max(1);
        recompute_str(&text);
        // match ev.input_type().as_ref() {
        // "insertLineBreak" | "insertParagraph" => *set_line_count.write() += 1,
        // "insertFromPaste" => {
        //     *set_line_count.write() += ev
        //         .data_transfer()
        //         .and_then(|x| x.get_data("text/plain").ok())
        //         .map_or(0, |t| t.lines().count())
        // },
        // _ => {}
        //}
    };

    view! {
        // <p>Editor <button on:click=recompute>Ready</button></p>

        <div id="editor-container">
            <ol class="line-numbers">
                <For
                    each=move || 1..=line_count.get()
                    key=|x| *x
                    let(line)
                    >
                    <li class="line-number">{line}</li>
                </For>
            </ol>
            <textarea node_ref=input_text on:input=update_line_counter contenteditable=true id="editor-area" spellcheck="false">
            {SAMPLE}
            </textarea>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_source_transitions_to_rendered_flowchart() {
        // Arrange / Act
        let result = evaluate_source(SAMPLE);

        // Assert
        let SourceEvaluation::Flowchart(root) = result else {
            panic!("sample must produce a flowchart");
        };
        assert_eq!(root.text(), "start");
        assert!(root.next().is_some());
    }

    #[test]
    fn empty_sources_transition_to_empty_state() {
        // Arrange
        let sources = ["", "   ", "\n\t", ";", " \n ; \n"];

        // Act / Assert
        for source in sources {
            assert!(
                matches!(evaluate_source(source), SourceEvaluation::Empty),
                "{source:?} must be empty"
            );
        }
    }

    #[test]
    fn invalid_source_transitions_to_parse_error_with_position() {
        // Arrange
        let source = "this is not a statement";

        // Act
        let result = evaluate_source(source);

        // Assert
        let SourceEvaluation::Error(message) = result else {
            panic!("invalid source must produce an error");
        };
        assert!(message.contains("line 1, column 1"));
        assert!(message.contains("unexpected input"));
    }

    #[test]
    fn document_can_recover_after_parse_error() {
        // Arrange
        let invalid = evaluate_source("???");
        assert!(matches!(invalid, SourceEvaluation::Error(_)));

        // Act
        let recovered = evaluate_source(r#"do "work""#);

        // Assert
        assert!(matches!(recovered, SourceEvaluation::Flowchart(_)));
    }

    #[test]
    fn document_can_return_to_empty_and_back_to_valid_state() {
        // Arrange
        let valid = evaluate_source(r#"term "start""#);
        assert!(matches!(valid, SourceEvaluation::Flowchart(_)));

        // Act
        let empty = evaluate_source("");
        let valid_again = evaluate_source(r#"term "end""#);

        // Assert
        assert!(matches!(empty, SourceEvaluation::Empty));
        assert!(matches!(valid_again, SourceEvaluation::Flowchart(_)));
    }

    #[test]
    fn conditional_source_is_recorded_as_decision() {
        // Arrange
        let source = r#"
            if "condition" {
                do "yes"
            } else {
                do "no"
            }
        "#;

        // Act
        let result = evaluate_source(source);

        // Assert
        let SourceEvaluation::Flowchart(root) = result else {
            panic!("conditional must produce a flowchart");
        };
        assert_eq!(root.text(), "condition");
    }

    #[test]
    fn sample_line_count_matches_editor_initialization() {
        // Act
        let lines = SAMPLE.lines().count();

        // Assert
        assert_eq!(lines, 11);
    }
}
