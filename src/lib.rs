/// A circular buffer.
// Assume the buffer capacity is `c`.
// `tail` indicates the location in which the next element can be inserted.
// `len` is the number of elements in the buffer.
// The (implied) head is `tail + len` (wrapping around).
pub struct CircularBuffer<T> {
    /// The `buffer` has some capacity and current length.
    /// When inserting, it is important to check that the
    /// current length is sufficient.
    buffer: Vec<T>,
    /// Position of the tail. Points to the next "empty" location
    /// that can be inserted into. Not valid when length == capacity.
    tail: usize,
    /// Number of elements currently held in the buffer.
    len: usize,
    /// Capacity of the buffer.
    cap: usize,
}

/// Error type for buffer operations.
#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    /// Tried to remove from an empty buffer.
    EmptyBuffer,
    /// Tried to insert into a full buffer.
    FullBuffer,
}

impl<T> CircularBuffer<T> {
    /// Make a new circular buffer.
    pub fn new(cap: usize) -> Self {
        let buffer = Vec::with_capacity(cap);
        Self { buffer, len: 0, tail: 0, cap }
    }

    /// Insert an element into the buffer if possible.
    /// Return an error if full.
    pub fn write(&mut self, element: T) -> Result<(), Error> {
        if self.len == self.cap {
            return Err(Error::FullBuffer);
        }
        let nbuf = self.buffer.len();
        if nbuf > self.tail {
            self.buffer[self.tail] = element;
        } else if nbuf == self.tail {
            self.buffer.push(element);
        } else {
            panic!("internal error: insert after buffer");
        }
        self.len += 1;
        self.tail = (self.tail + 1) % self.cap;
        Ok(())
    }

    pub fn read(&mut self) -> Result<T, Error> {
        todo!(
            "Read the oldest element from the CircularBuffer or return EmptyBuffer error if CircularBuffer is empty."
        );
    }

    pub fn clear(&mut self) {
        todo!("Clear the CircularBuffer.");
    }

    pub fn overwrite(&mut self, _element: T) {
        todo!(
            "Write the passed element to the CircularBuffer, overwriting the existing elements if CircularBuffer is full."
        );
    }
}
