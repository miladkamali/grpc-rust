fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::configure()
        .build_server(true)
        .build_client(true)
        // The first array is the files to compile, the second is the include directories
        .compile_protos(&["proto/helloworld.proto"], &["proto/"])?;

    Ok(())
}