use std::{env, fs, io::Write, path::PathBuf};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().collect();
    if args.len() != 4 || !(args[1] == "ru" || args[1] == "en") {
        return Err("usage: corpus-compiler ru|en source.txt output.vtc".into());
    }
    let bytes = vektortype_core::corpus::compile(&fs::read_to_string(&args[2])?, args[1] == "ru")?;
    let tmp = PathBuf::from(&args[3]).with_extension(format!("{}.tmp", std::process::id()));
    let mut f = fs::File::create_new(&tmp)?;
    f.write_all(&bytes)?;
    f.sync_all()?;
    fs::rename(tmp, &args[3])?;
    Ok(())
}
