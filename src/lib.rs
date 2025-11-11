/// A circular buffer.
// Assume the buffer capacity is `c`.
// `tail` indicates the location in which the next element can be inserted.
// `len` is the number of elements in the buffer.
// The (implied) head is `(tail + len) % c` (wrapping around).
pub struct CircularBuffer<T> {
    /// The `buffer` has some capacity and current length.
    /// When inserting, it is important to check that the
    /// current length is sufficient.
    buffer: Vec<Option<T>>,
    /// Position of the tail. Points to the next "empty" location
    /// that can be inserted into. Buffer is full when length == capacity.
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
        // We start with no backing store in the buffer,
        // since there's no good way to initialize it.
        // We will lazily increase the backing store as
        // we write into the buffer.
        // 
        // The cap can thus be very large without extra
        // cost: the buffer will only grow as more elements
        // are inserted than removed.
        let buffer = Vec::with_capacity(cap);
        Self { buffer, len: 0, tail: 0, cap }
    }

    /// Insert an element into the buffer if possible.
    /// Return an error if full.
    pub fn write(&mut self, element: T) -> Result<(), Error> {
        if self.len == self.cap {
            return Err(Error::FullBuffer);
        }

        // If the tail is currently pointing just past the
        // end of the buffer, we need to grow the buffer as
        // we store the element.
        let nbuf = self.buffer.len();
        if nbuf > self.tail {
            self.buffer[self.tail] = Some(element);
        } else if nbuf == self.tail {
            self.buffer.push(Some(element));
        } else {
            panic!("internal error: insert after buffer");
        }

        self.len += 1;
        self.tail = (self.tail + 1) % self.cap;
        Ok(())
    }

    /// Remove an element from the buffer if possible.
    /// Return an error if empty.
    pub fn read(&mut self) -> Result<T, Error> {
        if self.len == 0 || self.cap == 0 {
            return Err(Error::EmptyBuffer);
        }

        let head = (self.tail + self.len) % self.cap;
        // XXX Vec remove is o(n) where n is
        // the number of elements after the head
        // currently in the buffer. This could be
        // a lot.
        let result = self.buffer[head].take().unwrap();
        self.len -= 1;
        Ok(result)
    }

    /// Make the circular buffer empty.
    pub fn clear(&mut self) {
        self.len = 0;
        self.tail = 0;
        self.buffer.clear();
    }

    /// Write the passed element to the CircularBuffer,
    /// overwriting the existing elements if CircularBuffer
    /// is full.
    pub fn overwrite(&mut self, element: T) {
        if self.len < self.cap {
            self.write(element).unwrap();
        } else {
            self.buffer[self.tail] = Some(element);
            self.tail = (self.tail + 1) % self.cap;
        }
    }
}
