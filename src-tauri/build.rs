fn main() {
    // 图标在编译期被嵌入（macOS dev 下会用作 Dock 图标），
    // tauri-build 默认不监听 icons 目录，这里补上以便换图标后能触发重新编译。
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
