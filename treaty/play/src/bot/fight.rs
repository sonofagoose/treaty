//! The bot's fight with the creatures of one landmark, as a player might meet it: each landing on
//! its beat as its kind asks (a lunge or a line stepped aside from, toward the room's middle; a
//! ring jumped as it reaches him), struck in the pocket, closed in on out of it, and the hum held
//! once any is calm, so that each is tethered as it calms.

use accord_world::STEP;
use accord_world::combat::{Attack, Creature, State};

use super::way::{off, room, steer};
use crate::{Hands, Play};

/// A step of the fight with landmark `group`'s creatures; none once every one is tethered, for
/// the round-up.
pub(super) fn fight(o: &Play, now: u64, group: u8) -> Option<Hands> {
    let pack = &o.garden.pack;
    let mine = |c: &Creature| c.group == group && !c.healed();
    let wild: Vec<&Creature> = pack
        .creatures
        .iter()
        .filter(|c| mine(c) && c.wild())
        .collect();
    let loose: Vec<&Creature> = pack
        .creatures
        .iter()
        .filter(|c| mine(c) && matches!(c.state, State::Listening { .. }))
        .collect();
    if wild.is_empty() && loose.is_empty() {
        return None;
    }
    let calm = pack
        .creatures
        .iter()
        .any(|c| mine(c) && !c.wild() && !c.healed());
    let mut h = Hands {
        hum_held: calm,
        hum_down: calm && !o.voice.humming,
        hum_up: !calm && o.voice.humming,
        ..Hands::default()
    };
    if o.combat.down(now) {
        return Some(h);
    }
    let b = &o.hum.body;
    let me = [b.x, b.z];
    let (_, middle, reach) = room(o, group)?;
    // a ring about to reach him: a jump in place, a tap
    let scale = o.fight.feel.world_scale.max(0.05);
    let ring_near = o.combat.rings.iter().any(|r| {
        let d = off(o, [r.from[0], r.from[2]]);
        !r.passed && d <= r.reach && (d - r.radius) / (r.speed * scale).max(0.1) < 0.15
    });
    if ring_near && b.grounded {
        h.jump = true;
        return Some(h);
    }
    // a lunge or a line landing this step: a dodge to the side, toward the room's middle
    if let Some(t) = o.combat.threat(pack, &o.clock)
        && mine(&pack.creatures[t.id])
        && t.land_at >= now
        && t.land_at < now + u64::from(STEP)
        && o.combat.n.kinds[pack.creatures[t.id].kind].attack != Attack::Ring
    {
        let (dx, dz) = (me[0] - t.at[0], me[1] - t.at[2]);
        let d = dx.hypot(dz).max(0.001);
        let side = [-dz / d, dx / d];
        let inward = (middle[0] - me[0]) * side[0] + (middle[1] - me[1]) * side[1];
        let s = if inward >= 0.0 { 1.0 } else { -1.0 };
        h.stick = steer(o, [me[0] + side[0] * s, me[1] + side[1] * s], 1.0);
        h.dodge = true;
        return Some(h);
    }
    // the one to go for: the nearest wild one, else the nearest calm one not yet tethered
    let nearest = |cs: &[&Creature]| {
        cs.iter()
            .map(|c| ([c.at[0], c.at[2]], off(o, [c.at[0], c.at[2]])))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    };
    let Some((at, d)) = nearest(&wild).or_else(|| nearest(&loose)) else {
        return Some(h);
    };
    if o.combat.in_pocket(now) {
        // strike, closing to within reach
        h.strike = true;
        if d > 4.0 {
            h.stick = steer(o, at, 0.6);
        }
    } else if off(o, middle) > reach - 2.0 {
        // never near the room's edge
        h.stick = steer(o, middle, 0.6);
    } else if d > 4.5 {
        h.stick = steer(o, at, 0.6);
    } else if d < 3.0 && !wild.is_empty() {
        // a little off it
        h.stick = steer(o, [2.0 * me[0] - at[0], 2.0 * me[1] - at[1]], 0.4);
    }
    Some(h)
}
