use std::{env,fs::File,io::{BufReader,BufWriter},path::Path};
use nix_archive::nar::{encode_path,restore_reader,CaseHack};
fn main() -> Result<(),Box<dyn std::error::Error>> {
    let a:Vec<_>=env::args().collect();
    if a.len()!=4 {return Err("Usage: pid-nar package-root output.nar decoded-root".into())}
    let mut w=BufWriter::new(File::create(&a[2])?);
    encode_path(&mut w,Path::new(&a[1]),CaseHack::Disabled)?;
    drop(w);
    let mut r=BufReader::new(File::open(&a[2])?);
    restore_reader(&mut r,Path::new(&a[3]),CaseHack::Disabled)?;
    Ok(())
}
