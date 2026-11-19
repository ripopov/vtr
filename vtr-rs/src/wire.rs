//! Bounded, canonical decoding for independently framed VTR data.

use crate::{Error, Result};

pub(crate) const MAX_BLOCK_BYTES: usize = 1 << 30;

pub(crate) fn pack_columns<const N: usize>(columns: &[Vec<u8>; N]) -> Result<Vec<u8>> {
    use crate::varint::put_u64;
    let size = columns
        .iter()
        .try_fold(N * 10 + 10, |size, column| {
            size.checked_add(column.len())
                .filter(|size| *size < MAX_BLOCK_BYTES)
        })
        .ok_or_else(|| Error::corrupt("column block exceeds format limit"))?;
    let mut out = Vec::with_capacity(size);
    put_u64(&mut out, N as u64);
    for column in columns {
        put_u64(&mut out, column.len() as u64);
    }
    for column in columns {
        out.extend_from_slice(column);
    }
    Ok(out)
}

pub(crate) fn unpack_columns<const N: usize>(data: &[u8]) -> Result<[&[u8]; N]> {
    let mut cursor = Cursor::new(data);
    if cursor.var()? != N as u64 {
        return Err(Error::Corrupt("invalid column count"));
    }
    let mut lengths = [0; N];
    for length in &mut lengths {
        *length = usize::try_from(cursor.var()?)
            .map_err(|_| Error::Corrupt("column size exceeds usize"))?;
    }
    let mut columns = [&[][..]; N];
    for (column, length) in columns.iter_mut().zip(lengths) {
        *column = cursor.take(length)?;
    }
    cursor.done()?;
    Ok(columns)
}

pub(crate) fn compress(data: &[u8], compression: crate::Compression) -> Result<Vec<u8>> {
    if data.len() >= MAX_BLOCK_BYTES {
        return Err(Error::invalid("compression block exceeds format limit"));
    }
    let mut out = Vec::new();
    crate::codec::Compressor::new().compress_into(compression, data, &mut out)?;
    Ok(out)
}

pub(crate) fn decompress(data: &[u8], expected: usize) -> Result<Vec<u8>> {
    decompress_with(data, expected, &mut crate::codec::Decompressor::new())
}

pub(crate) fn decompress_with(
    data: &[u8],
    expected: usize,
    decoder: &mut crate::codec::Decompressor,
) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    decompress_blob(data, Some(expected), decoder, &mut out)?;
    Ok(out)
}

pub(crate) fn decompress_blob(
    data: &[u8],
    expected: Option<usize>,
    decoder: &mut crate::codec::Decompressor,
    out: &mut Vec<u8>,
) -> Result<()> {
    let mut cursor = Cursor::new(data);
    let codec = crate::Codec::from_u8(cursor.byte()?)?;
    let size = cursor.var()?;
    if size >= MAX_BLOCK_BYTES as u64 || expected.is_some_and(|n| size != n as u64) {
        return Err(Error::Corrupt("decompressed length exceeds bounds"));
    }
    if codec == crate::Codec::None && cursor.remaining() as u64 != size {
        return Err(Error::Corrupt("stored blob size mismatch"));
    }
    out.clear();
    let consumed = decoder.decompress_into(data, out)?;
    if consumed != data.len() || out.len() as u64 != size {
        return Err(Error::Corrupt("compressed blob size mismatch"));
    }
    Ok(())
}

pub(crate) fn decompress_any(data: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    decompress_blob(data, None, &mut crate::codec::Decompressor::new(), &mut out)?;
    Ok(out)
}

#[derive(Clone, Copy)]
pub(crate) struct Cursor<'a> {
    data: &'a [u8],
}

impl<'a> Cursor<'a> {
    #[inline]
    pub(crate) fn new(data: &'a [u8]) -> Self {
        Self { data }
    }

    #[inline]
    pub(crate) fn remaining(&self) -> usize {
        self.data.len()
    }

    #[inline]
    pub(crate) fn starts_with(&self, prefix: &[u8]) -> bool {
        self.data.starts_with(prefix)
    }

    #[inline]
    pub(crate) fn take(&mut self, size: usize) -> Result<&'a [u8]> {
        let (head, tail) = self
            .data
            .split_at_checked(size)
            .ok_or_else(|| Error::corrupt("truncated VTR data"))?;
        self.data = tail;
        Ok(head)
    }

    #[inline]
    pub(crate) fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    #[inline]
    pub(crate) fn fixed<const N: usize>(&mut self) -> Result<[u8; N]> {
        Ok(self.take(N)?.try_into().unwrap())
    }

    #[inline]
    pub(crate) fn u32(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.fixed()?))
    }

    #[inline]
    pub(crate) fn u64(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.fixed()?))
    }

    #[inline]
    pub(crate) fn var(&mut self) -> Result<u64> {
        let mut reader = crate::varint::Reader::new(self.data);
        let value = reader.u64()?;
        self.data = &self.data[reader.pos..];
        Ok(value)
    }

    #[inline]
    pub(crate) fn id(&mut self) -> Result<u32> {
        u32::try_from(self.var()?).map_err(|_| Error::Corrupt("identifier exceeds u32"))
    }

    #[inline]
    pub(crate) fn blob(&mut self) -> Result<&'a [u8]> {
        let size =
            usize::try_from(self.var()?).map_err(|_| Error::Corrupt("blob size exceeds usize"))?;
        self.take(size)
    }

    #[inline]
    pub(crate) fn text(&mut self) -> Result<&'a str> {
        std::str::from_utf8(self.blob()?).map_err(|_| Error::Corrupt("invalid UTF-8"))
    }

    #[inline]
    pub(crate) fn done(self) -> Result<()> {
        if self.data.is_empty() {
            Ok(())
        } else {
            Err(Error::Corrupt("trailing VTR data"))
        }
    }
}
