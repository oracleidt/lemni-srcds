fn main() {
    println!("cargo:rerun-if-changed=native/linux_tier0.c");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        cc::Build::new().file("native/linux_tier0.c").warnings(false).compile("lemni_linux_tier0");
    }
}
