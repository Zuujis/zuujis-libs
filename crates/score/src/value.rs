//! The written value nearest to a note's length.
use super::*;

pub(super) fn value(n: &Note, ppq: u32) -> (usize, u8) {
    if n.grace {
        return (3, 0);
    }
    let (actual, normal) = n.ratio.unwrap_or((1, 1));
    let ticks = u64::from(n.len) * u64::from(actual);
    let mut closest = (u64::MAX, 0, 0);
    for index in 0..7 {
        for (dots, factor) in [4, 6, 7].into_iter().enumerate() {
            let length = u64::from(ppq >> index) * factor * u64::from(normal);
            closest = closest.min((ticks.abs_diff(length), index, dots as u8));
        }
    }
    (closest.1, closest.2)
}

pub(super) fn exact(n: &Note, ppq: u32) -> bool {
    let (index, dots) = value(n, ppq);
    let (actual, normal) = n.ratio.unwrap_or((1, 1));
    let written = u64::from(ppq >> index) * [4, 6, 7][dots as usize] * u64::from(normal);
    written == u64::from(n.len) * u64::from(actual)
}
