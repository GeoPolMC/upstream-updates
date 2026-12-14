use crate::{Result, release::Release};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{BufReader, BufWriter, ErrorKind, Write},
    path::Path,
};
pub type State = BTreeMap<String, Option<Release>>;
fn parent(p: &Path) -> &Path {
    p.parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
}
pub fn lock(p: &Path) -> Result<File> {
    fs::create_dir_all(parent(p))?;
    let f = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(p.with_extension("lock"))?;
    f.try_lock()?;
    Ok(f)
}
pub fn load(p: &Path) -> Result<State> {
    match File::open(p) {
        Ok(f) => Ok(serde_json::from_reader(BufReader::new(f))?),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(State::new()),
        Err(e) => Err(e.into()),
    }
}
pub fn save(p: &Path, s: &State) -> Result<()> {
    let tmp = p.with_extension("tmp");
    let mut w = BufWriter::new(File::create(&tmp)?);
    serde_json::to_writer(&mut w, s)?;
    w.flush()?;
    w.get_ref().sync_all()?;
    drop(w);
    fs::rename(tmp, p)?;
    File::open(parent(p))?.sync_all()?;
    Ok(())
}
