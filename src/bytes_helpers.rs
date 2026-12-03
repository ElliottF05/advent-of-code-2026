pub trait BytesHelpers {
    fn lines(&self) -> impl Iterator<Item = &[u8]>;
}

impl BytesHelpers for [u8] {
    fn lines(&self) -> impl Iterator<Item = &[u8]> {
        self.split_inclusive(|b| *b == b'\n').map(|line| line.strip_suffix(b"\n").unwrap_or(line))
    }
}
