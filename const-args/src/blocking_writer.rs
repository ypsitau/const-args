pub(crate) struct BlockingWriter<'a, W>(&'a mut W);

impl<'a, W> BlockingWriter<'a, W> {
    pub(crate) fn new(writer: &'a mut W) -> Self {
        Self(writer)
    }
}

impl<W: embedded_io::Write> embedded_io::ErrorType for BlockingWriter<'_, W> {
    type Error = W::Error;
}

impl<W: embedded_io::Write> embedded_io_async::Write for BlockingWriter<'_, W> {
    async fn write(&mut self, buf: &[u8]) -> Result<usize, Self::Error> {
        embedded_io::Write::write(&mut *self.0, buf)
    }

    async fn flush(&mut self) -> Result<(), Self::Error> {
        embedded_io::Write::flush(&mut *self.0)
    }
}
