//! Entrypoint for `/vendor/bin/hw/android.hardware.thermal-service.qti`
//! (POCO F7 `onyx` / SM8735 running ColorOS 17).
//!
//! Supports both normal init-managed AIDL HAL daemon mode (no flags) and safe
//! live pre-flight diagnostic mode (`--self-test` / `--dump-status`).

use std::env;
use std::process;

use thermal_aidl::register_and_join_binder_service;
use thermal_engine::EngineCore;
use thermal_ffi::{tlog_err, tlog_info};

fn run_self_test() -> i32 {
    let mut core = EngineCore::initialize();
    let (_, _) = core.step_cycle(true);
    let dump = core.format_diagnostic_dump();
    let temps = core.query_temperatures(None);
    let thresh = core.query_thresholds(None);
    let cdevs = core.query_cooling_devices(None);

    println!("{dump}");
    println!(
        "AIDL Snapshot: temperatures={} thresholds={} cooling_devices={}",
        temps.len(),
        thresh.len(),
        cdevs.len()
    );
    for t in temps.iter().take(24) {
        println!(
            "  Temp [{:?}] {:<18} = {:.2} (sev={:?})",
            t.temp_type, t.name, t.value, t.throttling_status
        );
    }
    for cd in &cdevs {
        println!(
            "  Cdev [{:?}] {:<18} = {}",
            cd.cooling_type, cd.name, cd.value
        );
    }
    0
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--self-test" || a == "--dump-status") {
        process::exit(run_self_test());
    }
    if args.iter().any(|a| a == "--version" || a == "-V") {
        println!(
            "android.hardware.thermal-service.qti {} (POCO F7 onyx / ColorOS 17)",
            env!("CARGO_PKG_VERSION")
        );
        return;
    }

    tlog_info!("Starting android.hardware.thermal-service.qti (POCO F7 onyx / SM8735 / ColorOS 17)...");

    if let Err(err) = register_and_join_binder_service() {
        tlog_err!("Fatal error in android.hardware.thermal-service.qti: {err}");
        process::exit(1);
    }
}
