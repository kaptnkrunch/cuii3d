use tract_onnx::prelude::*;

fn main() {
    let model = tract_onnx::onnx()
        .model_for_path("some_path")
        .unwrap()
        .into_optimized()
        .unwrap()
        .into_runnable()
        .unwrap();

    println!("{:?}", std::any::type_name::<decltype!(model)>());
}
