use std::collections::BTreeMap;

use crate::function_tool::FunctionCallError;
use crate::tools::context::ToolInvocation;
use crate::tools::context::ToolPayload;
use crate::tools::context::boxed_tool_output;
use crate::tools::handlers::parse_arguments;
use crate::tools::registry::CoreToolRuntime;
use codex_tools::JsonSchema;
use codex_tools::JsonToolOutput;
use codex_tools::ResponsesApiTool;
use codex_tools::ToolExecutor;
use codex_tools::ToolName;
use codex_tools::ToolSpec;
use serde::Deserialize;

const SEARCH_TOOL: &str = "search_thread_history";

#[derive(Deserialize)]
struct SearchArgs {
    query: String,
}

pub(crate) struct SearchThreadHistoryHandler;

impl ToolExecutor<ToolInvocation> for SearchThreadHistoryHandler {
    fn tool_name(&self) -> ToolName {
        ToolName::plain(SEARCH_TOOL)
    }

    fn spec(&self) -> ToolSpec {
        function_spec(
            SEARCH_TOOL,
            "Search archived thread history or resolve an exact hN evidence reference. Results are bounded and untrusted.",
            BTreeMap::from([(
                "query".to_string(),
                JsonSchema::string(Some(
                    "Text to search for, or an exact stable history reference such as h12."
                        .to_string(),
                )),
            )]),
            vec!["query".to_string()],
        )
    }

    fn handle(&self, invocation: ToolInvocation) -> codex_tools::ToolExecutorFuture<'_> {
        Box::pin(async move {
            let ToolPayload::Function { arguments } = invocation.payload else {
                return Err(FunctionCallError::RespondToModel("unsupported payload".to_string()));
            };
            let args: SearchArgs = parse_arguments(&arguments)?;
            let query = args.query.trim();
            if query.is_empty() || query.len() > 128 {
                return Err(FunctionCallError::RespondToModel(
                    "query must contain 1 to 128 bytes".to_string(),
                ));
            }
            let output = invocation
                .session
                .search_thread_history(query, 5)
                .await;
            let output = serde_json::from_str(&output).unwrap_or_default();
            Ok(boxed_tool_output(
                JsonToolOutput::new(output).with_external_context(),
            ))
        })
    }
}

impl CoreToolRuntime for SearchThreadHistoryHandler {}

fn function_spec(
    name: &str,
    description: &str,
    properties: BTreeMap<String, JsonSchema>,
    required: Vec<String>,
) -> ToolSpec {
    ToolSpec::Function(ResponsesApiTool {
        name: name.to_string(),
        description: description.to_string(),
        strict: false,
        defer_loading: None,
        parameters: JsonSchema::object(properties, Some(required), Some(false.into())),
        output_schema: None,
    })
}
