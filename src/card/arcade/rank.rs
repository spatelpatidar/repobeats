//! Judges a day against the other days of the same profile, for the games that
//! give every active day a shape of its own (forest, aquarium). A fixed
//! contribution count would leave quiet profiles without the biggest shape.

pub struct Ranks {
    cuts: Vec<u32>,
    busiest: u32,
}

impl Ranks {
    /// `steps` are the shares of the active days, in percent, below each step to
    /// the next level. There is one level more than there are steps.
    pub fn new(counts: impl Iterator<Item = u32>, steps: &[usize]) -> Self {
        let mut active: Vec<u32> = counts.filter(|&c| c > 0).collect();
        active.sort_unstable();
        // percentiles, so one huge day does not push all the others down.
        // Each cut is the biggest count among the days below the step.
        let at = |p: usize| {
            let below = (active.len() * p / 100).saturating_sub(1);
            active.get(below).copied().unwrap_or(0)
        };
        Ranks {
            cuts: steps.iter().map(|&p| at(p)).collect(),
            busiest: active.last().copied().unwrap_or(0),
        }
    }

    /// The level of a day, counted from 1; `None` for a day without
    /// contributions. The busiest day gets the highest one. A day never gets a
    /// level above its count, so a very quiet year stays on the low levels.
    pub fn level(&self, count: u32) -> Option<usize> {
        if count == 0 {
            return None;
        }
        let by_share = if count >= self.busiest {
            self.cuts.len() + 1
        } else {
            1 + self.cuts.iter().filter(|&&cut| count > cut).count()
        };
        Some(by_share.min(count as usize))
    }

    /// The fewest contributions that reach this level, if any count does.
    pub fn from(&self, level: usize) -> Option<u32> {
        // the level never falls as the count grows, so halve the range: trying
        // every count would hang on a day with millions of contributions
        if self.busiest == 0 {
            return None;
        }
        let (mut low, mut high) = (1, self.busiest);
        while low < high {
            let middle = low + (high - low) / 2;
            if self.level(middle) < Some(level) {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        (self.level(low) == Some(level)).then_some(low)
    }

    /// The count above which a day is on the highest level by its share.
    pub fn top_cut(&self) -> u32 {
        self.cuts.last().copied().unwrap_or(0)
    }

    pub fn busiest(&self) -> u32 {
        self.busiest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEPS: [usize; 3] = [25, 60, 88];

    #[test]
    fn the_busiest_day_is_on_top_whatever_its_count() {
        for busiest in [4, 20, 200] {
            let ranks = Ranks::new((1..=busiest).chain([0, 0]), &STEPS);
            assert_eq!(ranks.level(busiest), Some(4), "{busiest}");
            assert_eq!(ranks.level(1), Some(1), "{busiest}");
            assert_eq!(ranks.level(0), None);
        }
    }

    #[test]
    fn a_quiet_year_stays_low_and_an_empty_one_has_no_levels() {
        let ranks = Ranks::new([1, 1, 1, 2].into_iter(), &STEPS);
        assert_eq!(ranks.level(2), Some(2));
        assert_eq!(ranks.from(3), None);
        assert_eq!(Ranks::new([0, 0].into_iter(), &STEPS).from(1), None);
    }

    #[test]
    fn a_huge_count_is_found_at_once() {
        let ranks = Ranks::new([1, 2, 3, u32::MAX].into_iter(), &STEPS);
        assert_eq!(ranks.from(4), Some(4));
    }
}
