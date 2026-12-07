use std::{error::Error, str::FromStr};

use anyhow::Context;

pub trait SliceHelpers<T> {
    fn lines(&self) -> impl Iterator<Item = &[u8]>
    where
        Self: AsRef<[u8]>,
    {
        self.as_ref()
            .split_inclusive(|b| *b == b'\n')
            .map(|line| line.strip_suffix(b"\n").unwrap_or(line))
    }

    fn try_parse<N: FromStr + Send + Sync>(&self) -> Result<N, anyhow::Error>
    where
        Self: AsRef<[u8]>,
        N::Err: Error + Send + Sync + 'static,
    {
        str::from_utf8(self.as_ref())?.parse().context("failed to parse bytes")
    }

    #[track_caller]
    fn parse<N: FromStr + Send + Sync>(&self) -> N
    where
        Self: AsRef<[u8]>,
        N::Err: Error + Send + Sync + 'static,
    {
        Self::try_parse(self).unwrap()
    }

    fn pairs<'a>(&'a self) -> impl Iterator<Item = (&'a T, &'a T)>
    where
        Self: AsRef<[T]>,
        T: 'a,
    {
        self.as_ref()
            .iter()
            .enumerate()
            .flat_map(|(i, a)| self.as_ref()[i + 1..].iter().map(move |b| (a, b)))
    }
}

impl<T> SliceHelpers<T> for [T] {}
