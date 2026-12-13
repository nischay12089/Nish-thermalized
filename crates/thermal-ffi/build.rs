use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    let target = env::var("TARGET").unwrap_or_default();
    if target != "aarch64-linux-android" {
        return;
    }

    // Build a clean link-time stub libbinder_ndk.so containing both public NDK
    // and LLNDK platform symbols (AServiceManager_*, ABinderProcess_*) so vendor
    // HAL binaries link cleanly with standard Android NDK toolchains without
    // requiring a full AOSP platform out/ tree.
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let stub_c = out_dir.join("binder_ndk_stub.c");
    let stub_so = out_dir.join("libbinder_ndk.so");

    let symbols = [
        "ABinderProcess_setThreadPoolMaxThreadCount",
        "ABinderProcess_startThreadPool",
        "ABinderProcess_joinThreadPool",
        "AServiceManager_addService",
        "AServiceManager_checkService",
        "AServiceManager_getService",
        "AIBinder_Class_define",
        "AIBinder_Class_setOnDump",
        "AIBinder_Class_disableInterfaceTokenHeader",
        "AIBinder_new",
        "AIBinder_isRemote",
        "AIBinder_isAlive",
        "AIBinder_ping",
        "AIBinder_linkToDeath",
        "AIBinder_unlinkToDeath",
        "AIBinder_getCallingUid",
        "AIBinder_getCallingPid",
        "AIBinder_incStrong",
        "AIBinder_decStrong",
        "AIBinder_associateClass",
        "AIBinder_getUserData",
        "AIBinder_prepareTransaction",
        "AIBinder_transact",
        "AIBinder_DeathRecipient_new",
        "AIBinder_DeathRecipient_delete",
        "AIBinder_DeathRecipient_setOnUnlinked",
        "AParcel_delete",
        "AParcel_setDataPosition",
        "AParcel_getDataPosition",
        "AParcel_writeStrongBinder",
        "AParcel_readStrongBinder",
        "AParcel_writeStatusHeader",
        "AParcel_readStatusHeader",
        "AParcel_writeString",
        "AParcel_readString",
        "AParcel_writeParcelableArray",
        "AParcel_readParcelableArray",
        "AParcel_writeInt32",
        "AParcel_writeUint32",
        "AParcel_writeInt64",
        "AParcel_writeUint64",
        "AParcel_writeFloat",
        "AParcel_writeBool",
        "AParcel_readInt32",
        "AParcel_readUint32",
        "AParcel_readInt64",
        "AParcel_readUint64",
        "AParcel_readFloat",
        "AParcel_readBool",
        "AParcel_writeFloatArray",
        "AParcel_writeInt32Array",
        "AStatus_newOk",
        "AStatus_fromExceptionCode",
        "AStatus_fromServiceSpecificError",
        "AStatus_fromServiceSpecificErrorWithMessage",
        "AStatus_fromStatus",
        "AStatus_isOk",
        "AStatus_delete",
    ];

    let mut c_src = String::from("// Auto-generated LLNDK link stub for libbinder_ndk.so\n");
    for sym in &symbols {
        c_src.push_str(&format!("void {sym}(void) {{}}\n"));
    }
    fs::write(&stub_c, c_src).expect("write binder_ndk_stub.c");

    let clang = env::var("ANDROID_NDK_CLANG").unwrap_or_else(|_| {
        "C:/Users/Nischay_12089/AppData/Local/Android/Sdk/ndk/29.0.14206865/toolchains/llvm/prebuilt/windows-x86_64/bin/aarch64-linux-android35-clang.cmd".to_string()
    });

    let status = Command::new(&clang)
        .args([
            "-shared",
            "-fPIC",
            "-Wl,-soname,libbinder_ndk.so",
            stub_c.to_str().unwrap(),
            "-o",
            stub_so.to_str().unwrap(),
        ])
        .status()
        .expect("failed to invoke NDK clang for libbinder_ndk stub");
    assert!(status.success(), "NDK clang failed building libbinder_ndk.so stub");

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=dylib=binder_ndk");
    println!("cargo:rustc-link-lib=dylib=log");
    println!("cargo:rustc-link-lib=dylib=c");
    println!("cargo:rustc-link-lib=dylib=m");
    println!("cargo:rustc-link-lib=dylib=dl");
}
