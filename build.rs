use std::{
    io::Error,
    process::{Command, Output},
};

fn main() {
    if !cfg!(target_os = "linux") {
        //let _ = Command::new("cd").arg("shaders/").output();
    }

    /*
    Command::new("glslc")
        .args(["shader.vert", "-o", "vert.spv"])
        .output()
        .expect("Shader compilation failure");
         */
    //dasdsads
    compile_shader("vert").expect("Vertex shader compilation failure");
    compile_shader("frag").expect("Fragment shader compilation failure");
    //println!("Test");
}

fn compile_shader(s: &str) -> Result<Output, Error> {
    let glsl_name = format!("shader.{}", s);
    let spv_name = format!("{}.spv", s);

    Command::new("glslc")
        .current_dir("./shaders")
        .args([glsl_name.as_str(), "-o", spv_name.as_str()])
        .output()
}
