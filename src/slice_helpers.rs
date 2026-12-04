pub trait SliceHelpers<T> {
    fn lines(&self) -> impl Iterator<Item = &[u8]>
    where
        Self: AsRef<[u8]>,
    {
        self.as_ref()
            .split_inclusive(|b| *b == b'\n')
            .map(|line| line.strip_suffix(b"\n").unwrap_or(line))
    }

    fn pairs<'a>(&'a self) -> impl Iterator<Item = (&'a T, &'a T)>
    where
        Self: AsRef<[T]>,
        T: 'a
    {
        self.as_ref()
            .iter()
            .enumerate()
            .flat_map(|(i, a)| self.as_ref()[i + 1..].iter().map(move |b| (a, b)))
    }
}

impl<T> SliceHelpers<T> for [T] {}
