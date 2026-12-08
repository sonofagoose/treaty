//! A body's figure: its sizes, for everything that asks how big it is (the solids that stop it,
//! where a rider sits, where the eye looks at it, how high its hands reach), and what it is made
//! of for the light (rings, struts and a nose: a lantern). Content gives it, so that another
//! figure, a person of lines, is a file and its drawing, and nothing that moves the body changes.

use serde::Deserialize;

use crate::content::Content;
use crate::solid;

/// A figure, as content gives it. Heights are over its feet, in metres.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Figure {
    /// How tall it stands, and how far its skin is from its middle line: for the solids.
    pub tall: f32,
    pub reach: f32,
    /// Its middle: where the eye's line of sight and a tether meet it.
    pub middle: f32,
    /// Where a rider sits.
    pub perch: f32,
    /// How high its hands reach.
    pub hands: f32,
    /// Its shadow's radius on what is under it.
    pub shadow: f32,
    /// Level rings, from its feet up.
    pub ring: Vec<Ring>,
    /// Upright lines from its first ring to its last.
    pub struts: Struts,
    /// The way it faces.
    pub nose: Nose,
}

/// A level ring of the figure: at this height, this wide.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ring {
    pub at: f32,
    pub radius: f32,
}

/// Struts from the first ring to the last: this many, the first turned this far round (radians).
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Struts {
    pub count: u32,
    pub turn: f32,
}

/// A line out of the figure the way it faces, at this height, this long.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Nose {
    pub at: f32,
    pub length: f32,
}

impl Figure {
    pub fn from_content(c: &Content) -> Result<Figure, String> {
        c.file("figure.toml")
    }

    /// Its size against the solids.
    #[must_use]
    pub fn solid(&self) -> solid::Body {
        solid::Body {
            reach: self.reach,
            tall: self.tall,
        }
    }
}

/// How the figure stands now, for the light: where its feet are and the way it faces (a bearing,
/// as a body's face is). Leans, squashes, flips and hangs join it with the moves.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub feet: [f32; 3],
    pub face: f32,
}
