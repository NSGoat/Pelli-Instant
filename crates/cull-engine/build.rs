fn main() {
    #[cfg(target_os = "macos")]
    if std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "macos") {
        println!("cargo:rerun-if-changed=src/apple_raw.m");
        cc::Build::new().file("src/apple_raw.m").flag("-fobjc-arc").flag("-fblocks").compile("apple_raw");
        for framework in ["Foundation", "CoreImage", "CoreGraphics"] {
            println!("cargo:rustc-link-lib=framework={framework}");
        }
    }
}
