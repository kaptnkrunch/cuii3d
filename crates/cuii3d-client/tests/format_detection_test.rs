use cuii3d_render::format_support::{detect_format_support, FormatSupport};
use wgpu::{Adapter, Instance, RequestAdapterOptions};

#[tokio::test]
async fn test_detect_format_support() {
    let instance = Instance::default();
    let adapter = instance
        .request_adapter(&RequestAdapterOptions::default())
        .await
        .expect("Failed to find an appropriate adapter");

    let support = detect_format_support(&adapter);
    
    // The test passes if it returns either Hdr or Ldr
    match support {
        FormatSupport::Hdr(format) => {
            println!("Adapter supports HDR: {:?}", format);
        }
        FormatSupport::Ldr => {
            println!("Adapter supports LDR fallback");
        }
    }
}
