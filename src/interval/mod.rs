#[derive(Clone)]
pub struct TStmp(i64);
impl TStmp {
    pub fn v(&self) -> i64 {
        self.0
    }
}

pub struct Interval<T: Clone> {
    start: TStmp,
    end: TStmp,
    val: T,
}

impl<T: Clone> Clone for Interval<T> {
    fn clone(&self) -> Self {
        Self {
            start: self.start.clone(),
            end: self.end.clone(),
            val: self.val.clone(),
        }
    }
}

impl<T: Clone> Interval<T> {
    pub fn contains(&self, t_point: &TStmp) -> bool {
        self.start.v() <= t_point.v() && self.end.v() >= t_point.v()
    }
}

pub fn select_intervals<T: Clone>(intervals: &[Interval<T>], t_point: &TStmp) -> Vec<Interval<T>> {
    let mut selected: Vec<Interval<T>> = Vec::new();
    for i in intervals {
        if i.contains(t_point) {
            selected.push(i.clone());
        }
    }
    selected
}

#[cfg(test)]
mod test_interval {
    use crate::interval::{Interval, TStmp, select_intervals};

    #[test]
    fn test_select_intervals() {
        let intervals = vec![
            Interval {
                start: TStmp(0),
                end: TStmp(10),
                val: 1,
            },
            Interval {
                start: TStmp(10),
                end: TStmp(20),
                val: 2,
            },
        ];
        let t_pt = TStmp(5);
        let expected = vec![Interval {
            start: TStmp(0),
            end: TStmp(10),
            val: 1,
        }];
        let selected = select_intervals(&intervals, &t_pt);
        assert_eq!(selected, expected);
    }
}
