/// A circular buffer.
// Assume the buffer capacity is `c`.
// `head` indicates the location from which the next element can be extracted.
// `len` is the number of elements in the buffer.
// The (implied) tail is `(head + len) % c` (wrapping around).
pub struct CircularBuffer<T> {
    /// The `buffer` has some capacity and current length.
    /// When inserting, it is important to check that the
    /// current length is sufficient.
    buffer: Vec<Option<T>>,
    /// Position of the head. Points to the current location
    /// that can be extracted from.
    head: usize,
    /// Number of elements currently held in the buffer.
    /// Buffer is full when length == capacity.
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
        Self { buffer, len: 0, head: 0, cap }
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
        let tail = (self.head + self.len) % self.cap;
        if nbuf > tail {
            assert!(self.buffer[tail].is_none());
            self.buffer[tail] = Some(element);
        } else if nbuf == tail {
            self.buffer.push(Some(element));
        } else {
            panic!("internal error: insert after buffer");
        }

        self.len += 1;
        Ok(())
    }

    /// Remove an element from the buffer if possible.
    /// Return an error if empty.
    pub fn read(&mut self) -> Result<T, Error> {
        if self.len == 0 || self.cap == 0 {
            return Err(Error::EmptyBuffer);
        }

        assert!(self.buffer[self.head].is_some());
        let result = self.buffer[self.head].take().unwrap();
        self.head = (self.head + 1) % self.cap;
        self.len -= 1;
        Ok(result)
    }

    /// Make the circular buffer empty.
    pub fn clear(&mut self) {
        self.len = 0;
        self.head = 0;
        self.buffer.clear();
    }

    /// Write the passed element to the CircularBuffer,
    /// overwriting the existing elements if CircularBuffer
    /// is full.
    pub fn overwrite(&mut self, element: T) {
        if self.len < self.cap {
            self.write(element).unwrap();
        } else {
            let tail = (self.head + self.len) % self.cap;
            self.buffer[tail] = Some(element);
            self.head = (self.head + 1) % self.cap;
        }
    }
}
