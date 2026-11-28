fn main() {
    println!("cargo:rerun-if-changed=luajit2");
    println!("cargo:rerun-if-changed=extras");
}
