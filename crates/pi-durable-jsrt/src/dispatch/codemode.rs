//! Code mode: `@earendil-works/pi-codemode` (`js/pi-codemode/`, `codemode.sdk.*` over the native
//! `pi-codemode` crate) and `@earendil-works/pi-durable/codemode` (`js/codemode/index.js`,
//! `codemode.*` over `pi_durable::codemode`).

use pi_codemode::declarations::json::{
    JsonToolDeclaration, render_json_declarations, render_json_tool_output_type,
    render_json_tool_sample, render_json_tool_signature, schema_to_json_type,
};
use pi_durable::codemode::describe::{
    CodemodeNamespace, DEFAULT_CODEMODE_INLINE_BUDGET, ToolMetadata, codemode_description,
    codemode_section,
};
use pi_durable::codemode::{CODEMODE_JOURNAL_DOC, CODEMODE_RUN_DOC, CODEMODE_STORE_DOC};
use pi_durable::harness::tool::NESTED_CALL_DOC;
use pi_durable::{CheckpointInfo, JsonObject, ToolDeclaration};
use pi_json::strict::{JsonString, Value};

use crate::errors::{HostError, HostResult};
use crate::host::{Args, Call, Dispatch, Methods};
use crate::value::HostValue;

pub mod sdk;

/// The code-mode method group.
pub struct CodemodeDispatch;

fn strict(value: &HostValue) -> HostResult<Value> {
    value.to_strict_omitting_undefined()
}

/// An optional character budget (`undefined` keeps the renderer's default).
fn budget(value: &HostValue) -> HostResult<Option<usize>> {
    match value {
        HostValue::Undefined | HostValue::Null => Ok(None),
        HostValue::Number(n) if n.is_finite() && *n >= 0.0 => Ok(Some(*n as usize)),
        HostValue::Number(n) if *n == f64::INFINITY => Ok(Some(usize::MAX)),
        _ => Err(HostError::type_error(
            "maxChars must be a non-negative number",
        )),
    }
}

fn optional_string(value: Option<&HostValue>) -> HostResult<Option<JsonString>> {
    match value {
        None | Some(HostValue::Undefined) => Ok(None),
        Some(HostValue::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(HostError::type_error("expected a string")),
    }
}

fn optional_schema(value: Option<&HostValue>) -> HostResult<Option<Value>> {
    match value {
        None | Some(HostValue::Undefined) => Ok(None),
        Some(v) => strict(v).map(Some),
    }
}

/// A `CodemodeTool`'s declaration fields (`execute` and other members are ignored).
fn declaration(value: &HostValue) -> HostResult<JsonToolDeclaration> {
    Ok(JsonToolDeclaration {
        name: match value.get("name") {
            Some(HostValue::String(s)) => s.clone(),
            _ => return Err(HostError::type_error("tool name must be a string")),
        },
        description: optional_string(value.get("description"))?,
        input_schema: optional_schema(value.get("inputSchema"))?,
        output_schema: optional_schema(value.get("outputSchema"))?,
        signature: optional_string(value.get("signature"))?,
    })
}

fn declarations(value: Option<&HostValue>) -> HostResult<Vec<JsonToolDeclaration>> {
    match value {
        None | Some(HostValue::Undefined) => Ok(Vec::new()),
        Some(HostValue::Array(items)) => items.iter().map(declaration).collect(),
        Some(_) => Err(HostError::type_error("expected an array of tools")),
    }
}

fn string(s: JsonString) -> HostValue {
    HostValue::String(s)
}

fn sdk_source_parse(_call: &Call, args: Args) -> HostResult<HostValue> {
    let input = args.string(0)?;
    match pi_codemode::parse_codemode_source_utf16(input.units()) {
        Ok(parsed) => {
            let mut options = Vec::new();
            if let Some(n) = parsed.options.max_output_tokens {
                options.push(("maxOutputTokens", HostValue::from(n as f64)));
            }
            if let Some(n) = parsed.options.timeout_ms {
                options.push(("timeoutMs", HostValue::from(n as f64)));
            }
            Ok(HostValue::object([
                ("code", string(parsed.code)),
                ("options", HostValue::object(options)),
            ]))
        }
        // The glue rethrows this as its `CodemodeSourceError`.
        Err(error) => Ok(HostValue::object([("error", string(error.message))])),
    }
}

/// A `pi_durable::Error` as the JS error upstream throws.
pub(crate) fn durable_error(error: pi_durable::Error) -> HostError {
    HostError::new(crate::errors::ErrorClass::Error, error.to_string())
}

/// The declaration and output schema of a JS tool registration (`codemode.section`).
fn tool_metadata(value: &HostValue) -> HostResult<ToolMetadata> {
    let schema = optional_schema(value.get("structuredOutputSchema"))?;
    let declaration = HostValue::object([
        ("name", value.get("name").cloned().unwrap_or_default()),
        (
            "description",
            value.get("description").cloned().unwrap_or_default(),
        ),
        (
            "parameters",
            value.get("parameters").cloned().unwrap_or_default(),
        ),
        (
            "constrainedSampling",
            value
                .get("constrainedSampling")
                .cloned()
                .unwrap_or_default(),
        ),
    ]);
    let object = JsonObject::try_from_value(strict(&declaration)?)
        .map_err(|e| HostError::type_error(e.to_string()))?;
    Ok(ToolMetadata {
        declaration: ToolDeclaration::from_tool(&object).map_err(durable_error)?,
        structured_output_schema: schema,
    })
}

fn namespace(value: &HostValue) -> HostResult<CodemodeNamespace> {
    let text = |key: &str| match value.get(key) {
        Some(HostValue::String(s)) => Ok(s.clone()),
        _ => Err(HostError::type_error(format!(
            "namespace {key} must be a string"
        ))),
    };
    Ok(CodemodeNamespace {
        name: text("name")?,
        prefix: text("prefix")?,
        description: optional_string(value.get("description"))?,
        instructions: optional_string(value.get("instructions"))?,
    })
}

fn section(_call: &Call, args: Args) -> HostResult<HostValue> {
    let tools = match args.get(0) {
        HostValue::Array(items) => items
            .iter()
            .map(tool_metadata)
            .collect::<HostResult<Vec<_>>>()?,
        _ => return Err(HostError::type_error("tools must be an array")),
    };
    let namespaces = match args.get(1) {
        HostValue::Array(items) => items
            .iter()
            .map(namespace)
            .collect::<HostResult<Vec<_>>>()?,
        _ => return Err(HostError::type_error("namespaces must be an array")),
    };
    let budget = args.f64(2)?;
    Ok(codemode_section(&tools, &namespaces, budget)
        .map_err(durable_error)?
        .map_or(HostValue::Undefined, HostValue::String))
}

/// The native checkpoint policy of a built-in document (`checkpointWhen` of the JS definitions).
fn doc_checkpoint(_call: &Call, args: Args) -> HostResult<HostValue> {
    let kind = args.text(0)?;
    let deltas = args.f64(1)?;
    let definition = match kind.as_str() {
        "pi.codemode.store" => CODEMODE_STORE_DOC.definition().clone(),
        "pi.codemode.run" => CODEMODE_RUN_DOC.definition().clone(),
        "pi.codemode.journal" => CODEMODE_JOURNAL_DOC.definition().clone(),
        "pi.tool.nested-call" => NESTED_CALL_DOC.definition().clone(),
        _ => {
            return Err(HostError::type_error(format!(
                "unknown built-in document {kind}"
            )));
        }
    };
    // The policies read only `info`; they are asked about the initial value (a family's from a
    // `null` seed, as `NestedCallDoc` takes none).
    let initial = definition
        .initial(None)
        .or_else(|_| definition.initial(Some(&Value::Null)))
        .map_err(durable_error)?;
    let info = CheckpointInfo {
        deltas_since_base: if deltas.is_finite() && deltas > 0.0 {
            deltas as usize
        } else {
            0
        },
    };
    Ok(HostValue::Bool(
        definition
            .checkpoint_when(&initial, &[], info)
            .map_err(durable_error)?,
    ))
}

impl Dispatch for CodemodeDispatch {
    fn register(&self, m: &mut Methods) {
        m.sync("codemode.constants", |_call, _args| {
            Ok(HostValue::object([
                (
                    "DEFAULT_CODEMODE_INLINE_BUDGET",
                    HostValue::from(DEFAULT_CODEMODE_INLINE_BUDGET),
                ),
                (
                    "CODEMODE_MODULE_VERSION",
                    HostValue::from(pi_durable::codemode::CODEMODE_MODULE_VERSION as f64),
                ),
                (
                    "CODEMODE_TOOL_NAME",
                    HostValue::string(pi_durable::codemode::CODEMODE_TOOL_NAME),
                ),
            ]))
        });
        m.sync("codemode.description", |_call, args| {
            Ok(string(codemode_description(
                args.get(0).as_bool() != Some(false),
            )))
        });
        m.sync("codemode.section", section);
        m.sync("codemode.docCheckpoint", doc_checkpoint);
        m.sync("codemode.sdk.constants", |_call, _args| {
            Ok(HostValue::object([
                (
                    "DEFAULT_INPUT_SCHEMA_MAX_CHARS",
                    HostValue::from(pi_codemode::DEFAULT_INPUT_SCHEMA_MAX_CHARS as f64),
                ),
                (
                    "MAX_OUTPUT_CHARS",
                    HostValue::from(pi_codemode::MAX_OUTPUT_CHARS as f64),
                ),
                (
                    "MAX_OUTPUT_ITEMS",
                    HostValue::from(pi_codemode::MAX_OUTPUT_ITEMS as f64),
                ),
                (
                    "MAX_STORE_TOTAL_CHARS",
                    HostValue::from(pi_codemode::MAX_STORE_TOTAL_CHARS as f64),
                ),
                (
                    "MAX_STORE_VALUE_CHARS",
                    HostValue::from(pi_codemode::MAX_STORE_VALUE_CHARS as f64),
                ),
                (
                    "DEFAULT_INTERRUPT_BUDGET",
                    HostValue::from(pi_codemode::DEFAULT_INTERRUPT_BUDGET as f64),
                ),
                (
                    "CODEMODE_OPTIONS_PREFIX",
                    HostValue::string(pi_codemode::CODEMODE_OPTIONS_PREFIX),
                ),
                (
                    "CODEMODE_SOURCE_GRAMMAR",
                    HostValue::string(pi_codemode::CODEMODE_SOURCE_GRAMMAR),
                ),
            ]))
        });
        m.sync("codemode.sdk.schemaToType", |_call, args| {
            let schema = strict(args.get(0))?;
            Ok(string(schema_to_json_type(&schema, budget(args.get(1))?)))
        });
        m.sync("codemode.sdk.renderToolSignature", |_call, args| {
            Ok(string(render_json_tool_signature(
                &declaration(args.get(0))?,
                budget(args.get(1))?,
            )))
        });
        m.sync("codemode.sdk.renderToolSample", |_call, args| {
            Ok(string(render_json_tool_sample(
                &declaration(args.get(0))?,
                budget(args.get(1))?,
            )))
        });
        m.sync("codemode.sdk.renderToolOutputType", |_call, args| {
            Ok(string(render_json_tool_output_type(
                optional_schema(Some(args.get(0)))?.as_ref(),
            )))
        });
        m.sync("codemode.sdk.renderDeclarations", |_call, args| {
            let options = args.get(0);
            Ok(string(render_json_declarations(
                &declarations(options.get("tools"))?,
                &declarations(options.get("globals"))?,
            )))
        });
        m.sync("codemode.sdk.identifier", |_call, args| {
            Ok(HostValue::string(
                &pi_codemode::declarations::json::to_json_codemode_identifier(args.string(0)?),
            ))
        });
        m.sync("codemode.sdk.parseSource", sdk_source_parse);
        sdk::register(m);
    }
}
