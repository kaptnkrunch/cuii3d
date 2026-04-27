use crate::network::input::InputCommand;
use serde::{Deserialize, Serialize};
use crate::utils::RingBuffer;

const DEFAULT_MAX_INPUTS: usize = 128;

#[derive(Debug)]
pub struct InputBuffer {
    pending: RingBuffer<InputCommand>,
    last_confirmed_seq: u32,
    last_confirmed_tick: u64,
    max_size: usize,
}

impl Default for InputBuffer {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_INPUTS)
    }
}

impl InputBuffer {
    pub fn new(max_size: usize) -> Self {
        Self {
            pending: RingBuffer::new(max_size),
            last_confirmed_seq: 0,
            last_confirmed_tick: 0,
            max_size,
        }
    }

    pub fn push(&mut self, input: InputCommand) {
        self.pending.push(input);
    }

    pub fn get_unconfirmed(&self) -> Vec<&InputCommand> {
        self.pending.iter().collect()
    }

    pub fn get_unconfirmed_since(&self, seq: u32) -> Vec<&InputCommand> {
        self.pending
            .iter()
            .filter(|input| input.seq > seq)
            .collect()
    }

    pub fn confirm(&mut self, confirmed_seq: u32, confirmed_tick: u64) {
        while let Some(front) = self.pending.pop_front() {
            if front.seq > confirmed_seq {
                self.pending.push_front(front);
                break;
            }
        }
        self.last_confirmed_seq = confirmed_seq;
        self.last_confirmed_tick = confirmed_tick;
    }

    pub fn next_seq(&self) -> u32 {
        self.last_confirmed_seq + self.pending.len() as u32 + 1
    }

    pub fn next_tick(&self) -> u64 {
        self.last_confirmed_tick + self.pending.len() as u64 + 1
    }

    pub fn last_confirmed(&self) -> (u32, u64) {
        (self.last_confirmed_seq, self.last_confirmed_tick)
    }

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    pub fn clear(&mut self) {
        self.pending.clear();
        self.last_confirmed_seq = 0;
        self.last_confirmed_tick = 0;
    }

    pub fn find_by_seq(&self, seq: u32) -> Option<&InputCommand> {
        self.pending.iter().find(|i| i.seq == seq)
    }

    pub fn find_by_tick(&self, tick: u64) -> Option<&InputCommand> {
        self.pending.iter().find(|i| i.tick == tick)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputFrame {
    pub tick: u64,
    pub inputs: Vec<InputCommand>,
}

impl InputFrame {
    pub fn new(tick: u64) -> Self {
        Self {
            tick,
            inputs: Vec::new(),
        }
    }

    pub fn add_input(&mut self, input: InputCommand) {
        self.inputs.push(input);
    }

    pub fn is_empty(&self) -> bool {
        self.inputs.is_empty()
    }
}
