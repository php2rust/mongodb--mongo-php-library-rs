//! `MongoDB\GridFS\StreamWrapper`: the stream wrapper of `gridfs://`.
//!
//! A bucket opens its streams with a context that holds the
//! [`CollectionWrapper`]. For other names (`gridfs://alias/filename`), the
//! context resolver that is set for the alias gives it. As PHP's static
//! property, the resolvers belong to the thread, and so does the
//! registration of the wrapper.
//!
//! Upstream: mongodb/mongodb src/GridFS/StreamWrapper.php

#![expect(
    clippy::disallowed_types,
    reason = "a resolver runs without a borrow of the list, as it may change the list"
)]

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard};

use php2rs_compatibility_tools::value::object::to_array;
use php2rs_compatibility_tools::value::stream::{
    Resource, SEEK_CUR, SEEK_END, stream_context_get_options,
};
use php2rs_compatibility_tools::value::stream_wrapper::{
    self, Answer, stream_get_wrappers, stream_wrapper_register, stream_wrapper_unregister,
};
use php2rs_compatibility_tools::value::{Key, PhpArray, PhpObject, PhpString, Thrown, Value};
use php2rs_ext_mongodb::bson::UtcDateTime;

use super::{CollectionWrapper, ReadableStream, WritableStream, exception as gridfs};
use crate::exception;
use crate::functions::option;

/// `$resolver($path, $mode, $context)`: the context for a name, with
/// `collectionWrapper`, and `file` (to read) or `filename` and `options`
/// (to write).
pub type ContextResolver = dyn Fn(&[u8], &[u8], &PhpArray) -> Result<PhpArray, Thrown>;

thread_local! {
    static CONTEXT_RESOLVERS: RefCell<Vec<(Vec<u8>, Rc<ContextResolver>)>> =
        const { RefCell::new(Vec::new()) };
}

#[derive(Debug)]
enum Stream {
    Readable(ReadableStream),
    Writable(WritableStream),
}

/// `MongoDB\GridFS\StreamWrapper`: what `wrapper_data` of
/// `stream_get_meta_data()` is.
#[derive(Debug, Default)]
pub struct StreamWrapper(Mutex<Option<Stream>>);

impl StreamWrapper {
    /// The class name.
    pub const CLASS: &'static str = "MongoDB\\GridFS\\StreamWrapper";

    /// `StreamWrapper::register($protocol)`: replaces a wrapper that has
    /// the name.
    pub fn register(protocol: &str) -> Result<(), Thrown> {
        if stream_get_wrappers().iter().any(|name| name == protocol) {
            stream_wrapper_unregister(protocol)?;
        }
        stream_wrapper_register(protocol, Self::CLASS, |context| {
            Box::new(Instance {
                context,
                object: Value::new_object(Self::default()),
            })
        })?;
        Ok(())
    }

    /// `StreamWrapper::setContextResolver($name, $resolver)`: `None`
    /// removes the resolver.
    pub fn set_context_resolver(name: &[u8], resolver: Option<Box<ContextResolver>>) {
        CONTEXT_RESOLVERS.with_borrow_mut(|resolvers| {
            resolvers.retain(|(other, _)| other != name);
            if let Some(resolver) = resolver {
                resolvers.push((name.to_vec(), Rc::from(resolver)));
            }
        });
    }

    fn stream(&self) -> Result<MutexGuard<'_, Option<Stream>>, Thrown> {
        self.0
            .lock()
            .map_err(|_| exception::runtime("The stream is unusable after a panic"))
    }

    /// Runs `f` on the opened stream.
    fn with<T>(&self, f: impl FnOnce(&mut Stream) -> Result<T, Thrown>) -> Result<T, Thrown> {
        (*self.stream()?).as_mut().map_or_else(
            || {
                Err(Thrown::new(
                    "AssertionError",
                    "assert($this->stream !== null)",
                    1,
                ))
            },
            f,
        )
    }

    /// `getFile()`: the raw file document.
    pub fn file(&self) -> Result<Value, Thrown> {
        self.with(|stream| Ok(stream.file()))
    }

    /// `stream_close()`.
    fn close(&self) -> Result<(), Thrown> {
        match &mut *self.stream()? {
            Some(Stream::Writable(stream)) => stream.close(),
            _ => Ok(()),
        }
    }
}

impl Stream {
    fn file(&self) -> Value {
        match self {
            Self::Readable(stream) => stream.file().clone(),
            Self::Writable(stream) => stream.file(),
        }
    }

    fn size(&self) -> i64 {
        match self {
            Self::Readable(stream) => stream.size(),
            Self::Writable(stream) => stream.size(),
        }
    }

    fn tell(&self) -> i64 {
        match self {
            Self::Readable(stream) => stream.tell(),
            Self::Writable(stream) => stream.size(),
        }
    }

    /// `stream_seek()`.
    fn seek(&mut self, offset: i64, whence: i64) -> Result<bool, Thrown> {
        let size = self.size();
        let offset = match whence {
            SEEK_CUR => offset.saturating_add(self.tell()),
            SEEK_END => offset.saturating_add(size),
            _ => offset,
        };
        match self {
            // It is always at its end.
            Self::Writable(_) => Ok(offset == size),
            Self::Readable(_) if offset < 0 || offset > size => Ok(false),
            Self::Readable(stream) => stream.seek(offset).map(|()| true),
        }
    }

    /// `stream_stat()`.
    fn stat(&self) -> PhpArray {
        let file = to_array(&self.file());
        let mode = match self {
            Self::Readable(_) => 0o100_444,
            Self::Writable(_) => 0o100_222,
        };
        let uploaded = file
            .get(&Key::from("uploadDate"))
            .and_then(Value::as_object)
            .and_then(|date| date.downcast_ref::<UtcDateTime>())
            .map_or(0, |date| date.millis().div_euclid(1000));
        let chunk_size = match file.get(&Key::from("chunkSize")) {
            Some(Value::Int(size)) => *size,
            _ => -1,
        };
        let fields = [
            ("dev", 0),
            ("ino", 0),
            ("mode", mode),
            ("nlink", 0),
            ("uid", 0),
            ("gid", 0),
            ("rdev", -1),
            ("size", self.size()),
            ("atime", 0),
            ("mtime", uploaded),
            ("ctime", uploaded),
            ("blksize", chunk_size),
            ("blocks", -1),
        ];
        let mut stat = PhpArray::new();
        for (index, (name, value)) in (0_i64..).zip(fields) {
            stat.insert(index, Value::Int(value));
            stat.insert(name, Value::Int(value));
        }
        stat
    }
}

/// `__destruct()`: the last chunk is written also when the stream was not
/// closed. What that throws is lost.
impl Drop for StreamWrapper {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

impl PhpObject for StreamWrapper {
    fn class(&self) -> &str {
        Self::CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

/// `explode('/', $path, 4)[$index] ?? ''`.
pub(super) fn path_part(path: &[u8], index: usize) -> &[u8] {
    path.splitn(4, |&byte| byte == b'/')
        .nth(index)
        .unwrap_or_default()
}

pub(super) const fn is_read_mode(mode: &[u8]) -> bool {
    matches!(mode, b"r" | b"rb")
}

pub(super) const fn is_write_mode(mode: &[u8]) -> bool {
    matches!(mode, b"w" | b"wb")
}

/// An instance that PHP makes for a stream or a call.
struct Instance {
    context: Option<Resource>,
    /// The [`StreamWrapper`] as the object that PHP sees.
    object: Value,
}

impl Instance {
    fn wrapper(&self) -> Result<&StreamWrapper, Thrown> {
        self.object
            .as_object()
            .and_then(|object| object.downcast_ref())
            .ok_or_else(|| exception::runtime("Not a GridFS stream wrapper"))
    }

    /// `getContext($path, $mode)`.
    fn context(&self, path: &[u8], mode: &[u8]) -> Result<(CollectionWrapper, PhpArray), Thrown> {
        let options = self
            .context
            .as_ref()
            .map(stream_context_get_options)
            .transpose()?
            .unwrap_or_default();
        let mut context = match option(&options, "gridfs") {
            None => PhpArray::new(),
            Some(Value::Array(context)) => context.clone(),
            Some(other) => return Err(gridfs::invalid_context(other)),
        };
        // With `fopen()`, the context can have options only.
        if option(&context, "collectionWrapper").is_none() {
            let alias = path_part(path, 2);
            let resolver = CONTEXT_RESOLVERS
                .with_borrow(|resolvers| {
                    resolvers
                        .iter()
                        .find(|(name, _)| name == alias)
                        .map(|(_, resolver)| Rc::clone(resolver))
                })
                .ok_or_else(|| gridfs::bucket_alias_not_registered(alias))?;
            context = resolver(path, mode, &context)?;
        }
        let Some(wrapper) = CollectionWrapper::of_context(&context) else {
            let other = option(&context, "collectionWrapper").unwrap_or(&Value::Null);
            return Err(gridfs::invalid_context_collection_wrapper(other));
        };
        Ok((wrapper.clone(), context))
    }

    /// `getContext($path, 'w')`: the wrapper and the file's name.
    fn named(&self, path: &[u8]) -> Result<(CollectionWrapper, PhpString), Thrown> {
        let (wrapper, context) = self.context(path, b"w")?;
        Ok((wrapper, filename(&context)))
    }

    fn open(&self, path: &[u8], mode: &[u8]) -> Result<(), Thrown> {
        let stream = if is_read_mode(mode) {
            let (wrapper, context) = self.context(path, mode)?;
            let file = option(&context, "file").cloned().unwrap_or_default();
            Stream::Readable(ReadableStream::new(wrapper, file)?)
        } else if is_write_mode(mode) {
            let (wrapper, context) = self.context(path, mode)?;
            let options = match option(&context, "options") {
                Some(Value::Array(options)) => options.clone(),
                _ => PhpArray::new(),
            };
            Stream::Writable(WritableStream::new(wrapper, &filename(&context), &options)?)
        } else {
            return Err(gridfs::open_mode_not_supported(mode));
        };
        *self.wrapper()?.stream()? = Some(stream);
        Ok(())
    }
}

/// `$context['filename']`.
fn filename(context: &PhpArray) -> PhpString {
    option(context, "filename")
        .and_then(Value::as_string)
        .cloned()
        .unwrap_or_default()
}

impl stream_wrapper::StreamWrapper for Instance {
    fn stream_open(&self, path: &[u8], mode: &[u8]) -> Answer<bool> {
        self.open(path, mode)?;
        Ok(true)
    }

    fn stream_read(&self, count: usize) -> Answer<Option<Vec<u8>>> {
        let length = i64::try_from(count).unwrap_or(i64::MAX);
        match &mut *self.wrapper()?.stream()? {
            Some(Stream::Readable(stream)) => Ok(Some(stream.read_bytes(length)?)),
            _ => Ok(Some(Vec::new())),
        }
    }

    fn stream_write(&self, data: &[u8]) -> Answer<Option<usize>> {
        match &mut *self.wrapper()?.stream()? {
            Some(Stream::Writable(stream)) => Ok(Some(stream.write_bytes(data)?)),
            _ => Ok(Some(0)),
        }
    }

    fn stream_eof(&self) -> Answer<bool> {
        match &*self.wrapper()?.stream()? {
            Some(Stream::Readable(stream)) => Ok(stream.is_eof()),
            _ => Ok(false),
        }
    }

    fn stream_tell(&self) -> Answer<Option<i64>> {
        Ok(Some(self.wrapper()?.with(|stream| Ok(stream.tell()))?))
    }

    fn stream_seek(&self, offset: i64, whence: i64) -> Answer<bool> {
        Ok(self.wrapper()?.with(|stream| stream.seek(offset, whence))?)
    }

    fn stream_flush(&self) -> Answer<bool> {
        Ok(true)
    }

    fn stream_stat(&self) -> Answer<Option<PhpArray>> {
        Ok(Some(self.wrapper()?.with(|stream| Ok(stream.stat()))?))
    }

    fn stream_close(&self) -> Answer<()> {
        Ok(self.wrapper()?.close()?)
    }

    fn url_stat(&self, path: &[u8]) -> Answer<Option<PhpArray>> {
        match self.open(path, b"r") {
            Err(thrown) if thrown.class == gridfs::FILE_NOT_FOUND_EXCEPTION => Ok(None),
            Err(thrown) => Err(thrown.into()),
            Ok(()) => self.stream_stat(),
        }
    }

    fn rename(&self, from: &[u8], to: &[u8]) -> Answer<bool> {
        let bucket = |path| (0..3).map(move |part| path_part(path, part));
        // `$toPath` must go on after the bucket of `$fromPath`.
        if !bucket(from).eq(bucket(to)) || to.splitn(4, |&byte| byte == b'/').count() < 4 {
            return Err(gridfs::rename_path_mismatch(from, to).into());
        }
        let (wrapper, filename) = self.named(from)?;
        let new_filename = PhpString::from(path_part(to, 3));
        if wrapper.update_filename_for_filename(&filename, &new_filename)? == 0 {
            return Err(gridfs::not_found_by_filename(from).into());
        }
        Ok(true)
    }

    fn unlink(&self, path: &[u8]) -> Answer<bool> {
        let (wrapper, filename) = self.named(path)?;
        if wrapper.delete_file_and_chunks_by_filename(&filename)? == 0 {
            return Err(gridfs::not_found_by_filename(path).into());
        }
        Ok(true)
    }

    fn object(&self) -> Value {
        self.object.clone()
    }
}
