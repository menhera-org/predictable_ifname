
fn main() -> std::io::Result<()> {
    let ifnames = predictable_ifname::get_predictable_names()?;
    for device in ifnames {
        println!("{}:", device.current_name);
        println!("  Path: {}", device.path.to_string_lossy());
        println!("  Predictable name: {}", device.predictable_name);
        println!("");
    }
    Ok(())
}
