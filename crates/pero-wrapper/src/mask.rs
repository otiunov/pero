//! The mask: the values that must not reach a log, and the masking of one stream of bytes.
//!
//! An occurrence is a place where the stream holds the bytes of a value. Every byte inside
//! an occurrence is covered, and every longest run of covered bytes is written as
//! [`MASK_TEXT`], once, however long the run is. Occurrences may overlap, touch and lie
//! inside each other: what is masked is their union.
//!
//! All values are searched at once, in one pass, with the automaton of Aho and Corasick:
//! a trie of the values with a failure link per state. The state after a byte tells two
//! things. Its depth is the length of the longest end of the stream that is a beginning of
//! a value: so many bytes are held back, because they may still become an occurrence. And
//! it knows the longest value that ends at this byte, which marks the byte at which that
//! occurrence starts; shorter values that end here lie inside it.
//!
//! The states are kept in flat tables that are cut to their length. A state has four
//! numbers, and every state but the first has one edge of a byte and a number. Only the
//! first state has a table with an entry for every byte value.

use std::collections::VecDeque;
use std::fmt;
use std::rc::Rc;

/// What is written in place of a masked value.
pub const MASK_TEXT: &str = "***";

/// The first state of the automaton: no end of the stream begins a value.
const START: usize = 0;

/// The prepared values, shared by a mask and its streams.
struct Tables {
    /// The state that the first state goes to for every byte; `START` when no value begins
    /// with the byte. This is the one table with an entry per byte value.
    first: [usize; 256],
    /// Per state, where its edges begin in `edge_bytes` and `edge_targets`. One more entry
    /// closes the edges of the last state.
    edges_start: Vec<usize>,
    /// Per state, the state to go on from when no edge fits: the longest proper end of the
    /// state that is a beginning of a value.
    fail: Vec<usize>,
    /// Per state, how many bytes lead to it.
    depth: Vec<usize>,
    /// Per state, the length of the longest value that ends in it, its own or one that a
    /// failure link reaches; 0 when none ends there.
    longest_end: Vec<usize>,
    /// The bytes of the edges, sorted within one state.
    edge_bytes: Vec<u8>,
    /// The states the edges lead to.
    edge_targets: Vec<usize>,
    /// The length of the longest value.
    longest: usize,
    /// The number of different values.
    values: usize,
}

/// The step of the automaton: the state after `byte`, coming from `state`.
fn step(
    first: &[usize; 256],
    edges_start: &[usize],
    edge_bytes: &[u8],
    edge_targets: &[usize],
    fail: &[usize],
    mut state: usize,
    byte: u8,
) -> usize {
    loop {
        if state == START {
            return first[usize::from(byte)];
        }
        let from = edges_start[state];
        let to = edges_start[state.saturating_add(1)];
        if let Ok(found) = edge_bytes[from..to].binary_search(&byte) {
            return edge_targets[from.saturating_add(found)];
        }
        state = fail[state];
    }
}

impl Tables {
    fn next(&self, state: usize, byte: u8) -> usize {
        step(
            &self.first,
            &self.edges_start,
            &self.edge_bytes,
            &self.edge_targets,
            &self.fail,
            state,
            byte,
        )
    }

    /// Prepares the values. `None` when there is no value that is not empty.
    fn build<I, S>(values: I) -> Option<Tables>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        // The trie while it grows: per state its edges, sorted by their byte. These lists
        // live only until the flat tables are written.
        let mut children: Vec<Vec<(u8, usize)>> = vec![Vec::new()];
        let mut ends: Vec<bool> = vec![false];
        let mut depth: Vec<usize> = vec![0];
        let mut longest = 0;
        let mut count: usize = 0;
        for value in values {
            let bytes = value.as_ref().as_bytes();
            if bytes.is_empty() {
                continue;
            }
            let mut state = START;
            for &byte in bytes {
                state = match children[state].binary_search_by_key(&byte, |edge| edge.0) {
                    Ok(found) => children[state][found].1,
                    Err(place) => {
                        let new = children.len();
                        children.push(Vec::new());
                        ends.push(false);
                        depth.push(depth[state].saturating_add(1));
                        children[state].insert(place, (byte, new));
                        new
                    }
                };
            }
            if !ends[state] {
                ends[state] = true;
                count = count.saturating_add(1);
            }
            longest = longest.max(bytes.len());
        }
        if count == 0 {
            return None;
        }

        // The flat tables, each with exactly the length it needs.
        let states = children.len();
        let mut first = [START; 256];
        for &(byte, target) in &children[START] {
            first[usize::from(byte)] = target;
        }
        let mut edges_start = Vec::with_capacity(states.saturating_add(1));
        let mut edge_bytes = Vec::with_capacity(states.saturating_sub(1));
        let mut edge_targets = Vec::with_capacity(states.saturating_sub(1));
        for edges in &children {
            edges_start.push(edge_bytes.len());
            for &(byte, target) in edges {
                edge_bytes.push(byte);
                edge_targets.push(target);
            }
        }
        edges_start.push(edge_bytes.len());
        drop(children);

        // The failure links, level by level: the link of a state is found over the link of
        // the state in front of it, which lies one level higher and is known already.
        let mut fail = vec![START; states];
        let mut longest_end = vec![0; states];
        let mut order: Vec<usize> = Vec::with_capacity(states);
        order.push(START);
        let mut looked = 0;
        while let Some(&state) = order.get(looked) {
            looked = looked.saturating_add(1);
            for edge in edges_start[state]..edges_start[state.saturating_add(1)] {
                let byte = edge_bytes[edge];
                let target = edge_targets[edge];
                let link = if state == START {
                    START
                } else {
                    step(
                        &first,
                        &edges_start,
                        &edge_bytes,
                        &edge_targets,
                        &fail,
                        fail[state],
                        byte,
                    )
                };
                fail[target] = link;
                // A value that ends in the state itself is longer than any that a link
                // reaches, because those are proper ends of it.
                longest_end[target] = if ends[target] {
                    depth[target]
                } else {
                    longest_end[link]
                };
                order.push(target);
            }
        }

        Some(Tables {
            first,
            edges_start,
            fail,
            depth,
            longest_end,
            edge_bytes,
            edge_targets,
            longest,
            values: count,
        })
    }
}

/// The values to mask, prepared once for both streams of a step.
/// `Default` is the mask without values. `Debug` shows no value.
#[derive(Default)]
pub struct Mask {
    /// `None`: the mask without values.
    tables: Option<Rc<Tables>>,
}

impl Mask {
    /// Empty values are ignored, and a value that is given twice counts once.
    pub fn new<I, S>(values: I) -> Mask
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        Mask {
            tables: Tables::build(values).map(Rc::new),
        }
    }

    /// The length in bytes of the longest value, or 0 when there is none.
    pub fn longest(&self) -> usize {
        self.tables.as_ref().map_or(0, |tables| tables.longest)
    }

    /// The mask of one stream, at the beginning of the stream.
    pub fn stream(&self) -> MaskStream {
        MaskStream {
            tables: self.tables.clone(),
            state: START,
            held: VecDeque::new(),
            covered: 0,
            in_run: false,
        }
    }
}

impl fmt::Debug for Mask {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Mask")
            .field(
                "values",
                &self.tables.as_ref().map_or(0, |tables| tables.values),
            )
            .finish_non_exhaustive()
    }
}

/// Masks one stream of bytes that arrives in pieces. `Debug` shows no value and no byte
/// of the stream.
pub struct MaskStream {
    tables: Option<Rc<Tables>>,
    /// The state of the automaton after the last byte.
    state: usize,
    /// The bytes that are not settled yet, oldest first: as many as the state is deep. Each
    /// has one number, the length of the longest occurrence that starts at it, or 0.
    held: VecDeque<(u8, usize)>,
    /// How many of the next bytes to settle lie inside an occurrence that started earlier.
    covered: usize,
    /// Whether the last settled byte was covered: its run has its replacement already.
    in_run: bool,
}

impl MaskStream {
    /// Takes the next bytes of the stream and appends to `out` every byte of the masked
    /// stream that these bytes settle.
    pub fn push(&mut self, bytes: &[u8], out: &mut Vec<u8>) {
        let Some(tables) = self.tables.clone() else {
            out.extend_from_slice(bytes);
            return;
        };
        out.reserve(bytes.len());
        for &byte in bytes {
            let state = tables.next(self.state, byte);
            self.state = state;
            if state == START && self.held.is_empty() && self.covered == 0 {
                // The usual byte: it begins no value and nothing is held or covered.
                self.in_run = false;
                out.push(byte);
                continue;
            }
            self.held.push_back((byte, 0));
            // The longest value that ends at this byte: one mark at the byte it starts at,
            // however long the value is. That byte is still held, because the state is at
            // least as deep as the value is long.
            let ends_here = tables.longest_end[state];
            if ends_here > 0
                && let Some(start) = self.held.len().checked_sub(ends_here)
                && let Some(mark) = self.held.get_mut(start)
            {
                mark.1 = mark.1.max(ends_here);
            }
            // Everything in front of the longest end that is a beginning of a value is
            // settled: no occurrence can start there any more.
            let keep = tables.depth[state];
            while self.held.len() > keep {
                self.settle_one(out);
            }
        }
    }

    /// The stream ends here: appends what the held bytes give. Afterwards this value is at
    /// the beginning of a stream again.
    pub fn finish(&mut self, out: &mut Vec<u8>) {
        while !self.held.is_empty() {
            self.settle_one(out);
        }
        self.begin_anew();
    }

    /// The stream is cut off here although it has not ended: the held bytes are dropped,
    /// and nothing is appended anywhere. Afterwards this value is at the beginning of a
    /// stream again.
    pub fn cut_off(&mut self) {
        self.held.clear();
        self.begin_anew();
    }

    /// The number of bytes that were taken and are not settled yet.
    pub fn held(&self) -> usize {
        self.held.len()
    }

    /// Settles the oldest held byte: a covered byte gives the replacement when it is the
    /// first of its run and nothing otherwise, and any other byte is appended as it is.
    fn settle_one(&mut self, out: &mut Vec<u8>) {
        let Some((byte, starts)) = self.held.pop_front() else {
            return;
        };
        self.covered = self.covered.max(starts);
        if self.covered > 0 {
            self.covered = self.covered.saturating_sub(1);
            if !self.in_run {
                out.extend_from_slice(MASK_TEXT.as_bytes());
                self.in_run = true;
            }
        } else {
            self.in_run = false;
            out.push(byte);
        }
    }

    /// The beginning of a stream: no occurrence and no run spans this place.
    fn begin_anew(&mut self) {
        self.state = START;
        self.covered = 0;
        self.in_run = false;
    }
}

impl fmt::Debug for MaskStream {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("MaskStream")
            .field("held", &self.held.len())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
impl Mask {
    /// The bytes that the prepared values take, counted from the tables.
    pub(crate) fn table_bytes(&self) -> usize {
        let number = std::mem::size_of::<usize>();
        self.tables.as_ref().map_or(0, |tables| {
            std::mem::size_of::<Tables>()
                + number
                    * (tables.edges_start.capacity()
                        + tables.fail.capacity()
                        + tables.depth.capacity()
                        + tables.longest_end.capacity()
                        + tables.edge_targets.capacity())
                + tables.edge_bytes.capacity()
        })
    }
}
