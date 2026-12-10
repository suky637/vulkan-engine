use std::{
    fs::canonicalize,
    io::Error,
    path::PathBuf,
    process::{Command, Output},
    sync::LazyLock,
};

static SHADERS_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    canonicalize("../shaders/").expect("Failed to canonicalize shaders folder path")
});

fn main() {
    if !cfg!(target_os = "linux") {
        //let _ = Command::new("cd").arg("shaders/").output();
    }
    compile_shader("vert").expect("Vertex shader compilation failure");
    compile_shader("frag").expect("Fragment shader compilation failure");
}

fn compile_shader(s: &str) -> Result<Output, Error> {
    let glsl_name = format!("shader.{}", s);
    let spv_name = format!("{}.spv", s);

    Command::new("glslc")
        .current_dir(SHADERS_PATH.as_os_str())
        .args([glsl_name.as_str(), "-o", spv_name.as_str()])
        .output()
}
