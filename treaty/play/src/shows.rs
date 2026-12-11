//! What the play says of itself to whoever draws it, so that the drawing asks a question and does
//! not read the story's moments: which place Hum is free in, what is asked of the hands, how Drip
//! and Hum are to be shown.

use crate::{Act, Ending, Here, Opening, Place, Play, RATE};

/// What the opening asks of the hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// A call: R1.
    Call,
    /// A bar of calls on Drip's beat: R1, in time.
    Bar,
    /// A hum, in on his beat: R2 held.
    Hum,
}

impl Play {
    /// The place Hum is in: under the Garden while he is free there, the Garden otherwise.
    #[must_use]
    pub fn here(&self) -> &Place {
        if self.in_cave() {
            &self.below
        } else {
            &self.garden
        }
    }

    /// Hum is free in a place, every hand of his his own.
    #[must_use]
    pub fn free(&self) -> bool {
        matches!(self.act, Act::Free(_))
    }

    /// Hum is free in the Garden.
    #[must_use]
    pub fn in_garden(&self) -> bool {
        self.act == Act::Free(Here::Above)
    }

    /// Hum is free under the Garden.
    #[must_use]
    pub fn in_cave(&self) -> bool {
        self.act == Act::Free(Here::Below)
    }

    /// What is asked of the hands now, if anything is.
    #[must_use]
    pub fn ask(&self) -> Option<Ask> {
        match self.act {
            Act::Opening(Opening::AskCall) => Some(Ask::Call),
            Act::Opening(Opening::Bar) => Some(Ask::Bar),
            Act::Opening(Opening::AskHum | Opening::Humming) => Some(Ask::Hum),
            _ => None,
        }
    }

    /// Whether Drip is the one to look at: from the first ask until they are in together.
    #[must_use]
    pub fn drip_asks(&self) -> bool {
        matches!(
            self.act,
            Act::Opening(
                Opening::AskCall
                    | Opening::Called
                    | Opening::What
                    | Opening::Bar
                    | Opening::AskHum
                    | Opening::Humming
                    | Opening::Inside
            )
        )
    }

    /// Whether Drip shows his beat because a thing in time is asked for: the bar, and the hum.
    #[must_use]
    pub fn drip_keeps_the_ask(&self) -> bool {
        matches!(
            self.act,
            Act::Opening(Opening::Bar | Opening::AskHum | Opening::Humming)
        )
    }

    /// How far the last drop has swollen at the lip, 0 to 1: all the way once it has hung.
    #[must_use]
    pub fn drip_swollen(&self, now: u64) -> f32 {
        if self.act == Act::Opening(Opening::Hang) {
            ((now - self.since) as f32 / (RATE as f32 * self.n.time.hang)).min(1.0)
        } else {
            1.0
        }
    }

    /// How far Hum has lain down in the water, 0 to 1: lying through the evening's end.
    #[must_use]
    pub fn lying(&self, now: u64) -> f32 {
        match self.act {
            Act::Ending(Ending::Lie) => {
                ((now - self.since) as f32 / (RATE as f32 * self.evening.lie)).min(1.0)
            }
            Act::Ending(_) => 1.0,
            _ => 0.0,
        }
    }
}
