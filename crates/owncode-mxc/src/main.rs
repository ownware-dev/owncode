//! Minimal CLI entrypoint for the isolated `owncode-mxc-helper` binary.

use std::fs;
use std::process::ExitCode;

use owncode_core::MxcHelperRequest;
use owncode_mxc::{exec_streaming_request, probe_host, run_request};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();

    match args.as_slice() {
        [flag] if flag == "--probe" => {
            let report = probe_host();
            match serde_json::to_string_pretty(&report) {
                Ok(json) => {
                    println!("{json}");
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("failed to serialize probe report: {err}");
                    ExitCode::from(2)
                }
            }
        }
        [run_flag, req_path, resp_flag, resp_path]
            if run_flag == "--run-request" && resp_flag == "--response-file" =>
        {
            let Ok(req_bytes) = fs::read(req_path) else {
                eprintln!("failed to read MXC request file: {req_path}");
                return ExitCode::from(2);
            };
            let Ok(req) = serde_json::from_slice::<MxcHelperRequest>(&req_bytes) else {
                eprintln!("failed to parse MXC request JSON: {req_path}");
                return ExitCode::from(2);
            };
            let response = run_request(&req);
            match serde_json::to_vec(&response) {
                Ok(bytes) => {
                    if let Err(err) = fs::write(resp_path, bytes) {
                        eprintln!("failed to write MXC response file {resp_path}: {err}");
                        return ExitCode::from(2);
                    }
                    ExitCode::SUCCESS
                }
                Err(err) => {
                    eprintln!("failed to serialize MXC response: {err}");
                    ExitCode::from(2)
                }
            }
        }
        [exec_flag, req_path] if exec_flag == "--exec-request" => {
            let Ok(req_bytes) = fs::read(req_path) else {
                eprintln!("failed to read MXC exec request file: {req_path}");
                return ExitCode::from(2);
            };
            let Ok(req) = serde_json::from_slice::<MxcHelperRequest>(&req_bytes) else {
                eprintln!("failed to parse MXC exec request JSON: {req_path}");
                return ExitCode::from(2);
            };
            match exec_streaming_request(&req) {
                Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
                Err(err) => {
                    eprintln!("MXC streaming exec failed: {err}");
                    ExitCode::from(2)
                }
            }
        }
        _ => {
            eprintln!(
                "Usage:\n  owncode-mxc-helper --probe\n  owncode-mxc-helper --run-request <req.json> --response-file <resp.json>\n  owncode-mxc-helper --exec-request <req.json>"
            );
            ExitCode::from(2)
        }
    }
}
