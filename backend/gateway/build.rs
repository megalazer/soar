fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_build::configure()
        .compile(
            &[
                "../proto/soar/search.proto",
                "../proto/soar/booking.proto",
                "../proto/soar/common.proto",
            ],
            &["../proto"],
        )?;
    Ok(())
}
