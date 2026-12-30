const OPENCC_VERSION: &str = "1.4.2";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let opencc = pkg_config::probe_library("opencc")
        .expect("OpenCC is required for search keys");
    assert_eq!(
        opencc.version, OPENCC_VERSION,
        "search keys require OpenCC {OPENCC_VERSION}"
    );

    let pc_dir = pkg_config::get_variable("opencc", "pcfiledir")
        .expect("OpenCC pkg-config directory");
    println!("cargo:rerun-if-changed={pc_dir}/opencc.pc");

    let prefix = pkg_config::get_variable("opencc", "prefix")
        .expect("OpenCC installation prefix");
    println!(
        "cargo:rustc-env=OPENCC_T2S_CONFIG={prefix}/share/opencc/t2s.json"
    );
}
