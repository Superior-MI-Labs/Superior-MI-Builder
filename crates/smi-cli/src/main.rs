use std::env;
use std::fs::File;
use std::io::Read;
use std::process::ExitCode;

use smi_cli::{
    execute_request, BuilderBundle, BuilderRequestDocument, BuilderResponse,
    BuilderResponseDocument,
};
use smi_compiler::describe_semantic_version as compiler_version;
use smi_ir::SemanticVersion;
use smi_runtime::describe_semantic_version as runtime_version;

const MAX_INPUT_BYTES: usize = 64 * 1024 * 1024;
const READ_LIMIT_BYTES: u64 = 64 * 1024 * 1024 + 1;

fn main() -> ExitCode {
    let mut arguments = env::args();
    let _program = arguments.next();
    let Some(command) = arguments.next() else {
        return emit_banner();
    };
    let Some(bundle_path) = arguments.next() else {
        return emit_usage_error();
    };
    let Some(request_path) = arguments.next() else {
        return emit_usage_error();
    };
    if command != "builder" || arguments.next().is_some() {
        return emit_usage_error();
    }

    match run_builder(&bundle_path, &request_path) {
        Ok(document) => match serde_json::to_string(&document) {
            Ok(encoded) => {
                println!("{encoded}");
                ExitCode::SUCCESS
            }
            Err(error) => emit_error("B6700", &format!("cannot encode builder response: {error}")),
        },
        Err((code, message)) => emit_error(code, &message),
    }
}

fn emit_banner() -> ExitCode {
    let semantic = SemanticVersion::new(1, 0, 0);
    println!("Superior MI Builder");
    println!("{}", compiler_version(semantic));
    println!("{}", runtime_version(semantic));
    println!("agent protocol: smi-cli builder <bundle.json> <request.json>");
    ExitCode::SUCCESS
}

fn emit_usage_error() -> ExitCode {
    emit_error(
        "B6700",
        "usage: smi-cli builder <bundle.json> <request.json>",
    )
}

fn run_builder(
    bundle_path: &str,
    request_path: &str,
) -> Result<BuilderResponseDocument, (&'static str, String)> {
    let bundle_bytes = read_bounded(bundle_path)?;
    let request_bytes = read_bounded(request_path)?;
    let bundle: BuilderBundle = serde_json::from_slice(&bundle_bytes)
        .map_err(|error| ("B6700", format!("invalid builder bundle JSON: {error}")))?;
    let request: BuilderRequestDocument = serde_json::from_slice(&request_bytes)
        .map_err(|error| ("B6700", format!("invalid builder request JSON: {error}")))?;
    execute_request(&bundle, &request).map_err(|error| (error.code(), error.to_string()))
}

fn read_bounded(path: &str) -> Result<Vec<u8>, (&'static str, String)> {
    let file =
        File::open(path).map_err(|error| ("B6700", format!("cannot open '{path}': {error}")))?;
    let mut bytes = Vec::new();
    file.take(READ_LIMIT_BYTES)
        .read_to_end(&mut bytes)
        .map_err(|error| ("B6700", format!("cannot read '{path}': {error}")))?;
    if bytes.len() > MAX_INPUT_BYTES {
        return Err((
            "B6700",
            format!("builder input '{path}' exceeds {MAX_INPUT_BYTES} bytes"),
        ));
    }
    Ok(bytes)
}

fn emit_error(code: &'static str, message: &str) -> ExitCode {
    let document = BuilderResponseDocument::new(BuilderResponse::Error {
        code: code.to_owned(),
        message: message.to_owned(),
    });
    match serde_json::to_string(&document) {
        Ok(encoded) => eprintln!("{encoded}"),
        Err(_) => eprintln!("{{\"status\":\"fatal\",\"code\":\"B6700\"}}"),
    }
    ExitCode::FAILURE
}
