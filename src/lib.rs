//! Integer model: millimetres, grams, mAh, hundredths of a volt.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use serde::{Deserialize, Serialize};
pub type Point = [u32; 3];
pub const MAX_ITEMS: usize = 32;
pub const POWER: usize = 4;
pub const NAMES: [&str; 8] = [
    "의류 팩",
    "운동화",
    "세면 파우치",
    "카메라",
    "보조배터리",
    "노트북",
    "책",
    "직접 추가",
];
pub const BAGS: [(Point, u32); 4] = [
    ([520, 380, 200], 2400),
    ([610, 430, 260], 3500),
    ([710, 490, 300], 4500),
    ([400, 300, 150], 650),
];
pub const RULES: [(Point, u32, u32); 4] = [
    ([550, 400, 200], 0, 7000),
    ([550, 400, 200], 0, 10000),
    ([0; 3], 1150, 12000),
    ([400, 300, 150], 0, 0),
];

pub fn number(text: &str, scale: u32, min: u32, max: u32) -> Option<u32> {
    let n = text.trim().parse::<f64>().ok()? * scale as f64;
    (n.is_finite() && n >= min as f64 && n <= max as f64 && (n.round() - n).abs() < 1e-7)
        .then(|| n.round() as u32)
}
pub fn volume(d: Point) -> u64 {
    d.into_iter().map(u64::from).product()
}
pub fn sum(d: Point) -> u32 {
    d.into_iter().sum()
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Band {
    Standard,
    Approval,
    Forbidden,
}
pub fn energy(mah: u32, cv: u32) -> (f64, Band) {
    let n = u64::from(mah) * u64::from(cv);
    (
        n as f64 / 100000.,
        match n {
            0..=10_000_000 => Band::Standard,
            10_000_001..=16_000_000 => Band::Approval,
            _ => Band::Forbidden,
        },
    )
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Item {
    pub kind: usize,
    pub dims: Point,
    pub grams: u32,
    pub mah: u32,
    pub cv: u32,
    pub pos: Option<Point>,
    pub rot: usize,
}
const ORDER: [[usize; 3]; 6] = [
    [0, 1, 2],
    [1, 0, 2],
    [0, 2, 1],
    [2, 0, 1],
    [1, 2, 0],
    [2, 1, 0],
];
impl Item {
    pub fn new(kind: usize) -> Self {
        let (dims, grams) = [
            ([280, 220, 150], 1200),
            ([290, 150, 120], 750),
            ([220, 160, 110], 450),
            ([180, 150, 130], 650),
            ([140, 70, 25], 350),
            ([320, 220, 20], 1350),
            ([210, 150, 30], 400),
            ([100; 3], 200),
        ][kind];
        Self {
            kind,
            dims,
            grams,
            mah: 20000,
            cv: 370,
            pos: None,
            rot: 0,
        }
    }
    pub fn size(&self) -> Point {
        ORDER[self.rot].map(|i| self.dims[i])
    }
    fn valid(&self) -> bool {
        self.kind < NAMES.len()
            && self.rot < 6
            && good_dims(self.dims)
            && self.grams <= 100000
            && (1..=1000000).contains(&self.mah)
            && (1..=10000).contains(&self.cv)
            && self.pos.is_none_or(|p| p.iter().all(|&v| v <= 2050))
    }
}
fn good_dims(d: Point) -> bool {
    d.into_iter().all(|v| (10..=2000).contains(&v))
}
pub fn overlaps(a: Point, ad: Point, b: Point, bd: Point) -> bool {
    (0..3).all(|i| a[i] < b[i] + bd[i] && b[i] < a[i] + ad[i])
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct State {
    pub bag: usize,
    pub body: Point,
    pub tare: u32,
    pub expanded: bool,
    pub wheels: bool,
    pub rule: usize,
    pub limits: Point,
    pub total: u32,
    pub cap: u32,
    pub items: Vec<Item>,
    pub snapshot: Option<Vec<Item>>,
}
#[derive(PartialEq, Debug)]
pub enum Verdict {
    Ok,
    Size,
    Heavy,
    Unpacked,
    Battery,
}
impl Default for State {
    fn default() -> Self {
        let mut s = Self {
            bag: 0,
            body: BAGS[0].0,
            tare: BAGS[0].1,
            expanded: false,
            wheels: true,
            rule: 0,
            limits: RULES[0].0,
            total: 0,
            cap: 7000,
            items: (0..5).map(Item::new).collect(),
            snapshot: None,
        };
        s.pack();
        s
    }
}
impl State {
    pub fn set_bag(&mut self, i: usize) {
        self.bag = i;
        (self.body, self.tare) = BAGS[i];
        self.expanded = false;
        self.wheels = i != 3;
        self.pack();
    }
    pub fn set_rule(&mut self, i: usize) {
        self.rule = i;
        (self.limits, self.total, self.cap) = RULES[i];
    }
    pub fn inside(&self) -> Point {
        let mut d = self.body;
        if self.expanded {
            d[1] += 40
        }
        d
    }
    pub fn outside(&self) -> Point {
        let mut d = self.inside();
        if self.wheels {
            d[0] += 30
        }
        d
    }
    pub fn weight(&self) -> u32 {
        self.tare + self.items.iter().map(|t| t.grams).sum::<u32>()
    }
    pub fn used(&self) -> u64 {
        self.items
            .iter()
            .filter(|t| t.pos.is_some())
            .map(|t| volume(t.dims))
            .sum()
    }
    pub fn excess(&self) -> bool {
        if self.total > 0 {
            sum(self.outside()) > self.total
        } else {
            (0..3).any(|i| self.outside()[i] > self.limits[i])
        }
    }
    pub fn batteries(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(|t| t.kind == POWER)
    }
    pub fn verdict(&self) -> Verdict {
        if self
            .batteries()
            .any(|t| energy(t.mah, t.cv).1 != Band::Standard)
            || self.batteries().count() > 2
        {
            Verdict::Battery
        } else if self.excess() {
            Verdict::Size
        } else if self.cap > 0 && self.weight() > self.cap {
            Verdict::Heavy
        } else if self.items.iter().any(|t| t.pos.is_none()) {
            Verdict::Unpacked
        } else {
            Verdict::Ok
        }
    }
    fn fits(&self, index: usize, p: Point, d: Point) -> bool {
        let bin = self.inside();
        (0..3).all(|k| p[k] <= bin[k] && p[k] + d[k] <= bin[k])
            && self
                .items
                .iter()
                .enumerate()
                .all(|(i, t)| i == index || t.pos.is_none_or(|q| !overlaps(p, d, q, t.size())))
    }
    pub fn place(&mut self, index: usize, p: Point) -> bool {
        if index >= self.items.len() || !self.fits(index, p, self.items[index].size()) {
            return false;
        }
        self.items[index].pos = Some(p);
        true
    }
    // Extreme coordinates include intersections of faces of different boxes.
    fn find_slot(&self, i: usize, rotations: &[usize]) -> Option<(Point, usize)> {
        let mut axes = [vec![0], vec![0], vec![0]];
        for (j, t) in self.items.iter().enumerate() {
            if i == j {
                continue;
            }
            if let Some(p) = t.pos {
                for k in 0..3 {
                    axes[k].push(p[k] + t.size()[k])
                }
            }
        }
        for axis in &mut axes {
            axis.sort_unstable();
            axis.dedup()
        }
        let bin = self.inside();
        for &z in &axes[2] {
            for &r in rotations {
                for &y in &axes[1] {
                    for &x in &axes[0] {
                        let p = [x, y, z];
                        let d = ORDER[r].map(|k| self.items[i].dims[k]);
                        if z + d[2] <= bin[2] && self.fits(i, p, d) {
                            return Some((p, r));
                        }
                    }
                }
            }
        }
        None
    }
    pub fn rotate(&mut self, i: usize) -> bool {
        if i >= self.items.len() {
            return false;
        }
        let old = self.items[i].rot;
        for step in 1..6 {
            let r = (old + step) % 6;
            let d = ORDER[r].map(|k| self.items[i].dims[k]);
            if d == self.items[i].size() {
                continue;
            }
            let here = self.items[i].pos.filter(|&p| self.fits(i, p, d));
            if let Some(p) = here.or_else(|| self.find_slot(i, &[r]).map(|v| v.0)) {
                self.items[i].rot = r;
                self.items[i].pos = Some(p);
                return true;
            }
        }
        false
    }
    pub fn pack(&mut self) {
        let mut ids: Vec<_> = (0..self.items.len()).collect();
        ids.sort_by_key(|&i| std::cmp::Reverse(volume(self.items[i].dims)));
        for t in &mut self.items {
            t.pos = None;
            t.rot = 0;
        }
        for i in ids {
            if let Some((p, r)) = self.find_slot(i, &[0, 1, 2, 3, 4, 5]) {
                self.items[i].pos = Some(p);
                self.items[i].rot = r;
            }
        }
    }
    pub fn hash(&self) -> String {
        format!(
            "#v1.{}",
            URL_SAFE_NO_PAD.encode(serde_json::to_vec(self).unwrap_or_default())
        )
    }
    pub fn decode(hash: &str) -> Option<Self> {
        if hash.len() > 20000 {
            return None;
        }
        let bytes = URL_SAFE_NO_PAD.decode(hash.strip_prefix("#v1.")?).ok()?;
        let s: Self = serde_json::from_slice(&bytes).ok()?;
        let valid = |items: &[Item]| items.len() <= MAX_ITEMS && items.iter().all(Item::valid);
        if s.bag >= 4
            || s.rule >= 4
            || !good_dims(s.body)
            || s.tare > 100000
            || s.cap > 100000
            || !(if s.rule == 2 {
                (10..=6000).contains(&s.total) && s.limits == [0; 3]
            } else {
                s.total == 0 && good_dims(s.limits)
            })
            || !valid(&s.items)
            || !s.snapshot.as_deref().is_none_or(valid)
        {
            return None;
        }
        s.items
            .iter()
            .enumerate()
            .all(|(i, t)| t.pos.is_none_or(|p| s.fits(i, p, t.size())))
            .then_some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn energy_20k() {
        assert_eq!(energy(20000, 370), (74., Band::Standard))
    }
    #[test]
    fn energy_27k() {
        assert_eq!(energy(27000, 370), (99.9, Band::Standard))
    }
    #[test]
    fn exact_thresholds() {
        for (mah, b) in [
            (25000, Band::Standard),
            (25001, Band::Approval),
            (40000, Band::Approval),
            (40001, Band::Forbidden),
        ] {
            assert_eq!(energy(mah, 400).1, b)
        }
    }
    #[test]
    fn sum_limit() {
        let mut s = State::default();
        s.set_rule(2);
        s.body = [600, 320, 200];
        assert!(!s.excess());
        s.body[2] += 1;
        assert!(s.excess())
    }
    #[test]
    fn wheels() {
        let mut s = State {
            body: [530, 380, 200],
            ..State::default()
        };
        assert_eq!(s.verdict(), Verdict::Size);
        s.wheels = false;
        assert_eq!(s.verdict(), Verdict::Ok)
    }
    #[test]
    fn expansion() {
        let s = State {
            expanded: true,
            ..State::default()
        };
        assert_eq!(s.outside()[1], 420);
        assert!(s.excess())
    }
    #[test]
    fn overweight() {
        let mut s = State::default();
        s.cap = s.weight();
        assert_eq!(s.verdict(), Verdict::Ok);
        s.cap -= 1;
        assert_eq!(s.verdict(), Verdict::Heavy)
    }
    #[test]
    fn non_overlap() {
        let mut s = State::default();
        assert!(s.items.iter().all(|t| t.pos.is_some()));
        s.items.extend((0..24).map(|i| Item::new(i % 8)));
        s.pack();
        for (i, t) in s.items.iter().enumerate() {
            if let Some(p) = t.pos {
                assert!(s.fits(i, p, t.size()))
            }
        }
        assert!(s.used() <= volume(s.inside()));
        assert!(s.items.iter().any(|t| t.pos.is_none()));
    }
    #[test]
    fn rejects_bad_input() {
        for x in ["", "-", "NaN", "inf", "-inf", "1e999", "1.23", "-1", "201"] {
            assert_eq!(number(x, 10, 10, 2000), None)
        }
        for h in ["#v1.", "#v1.e30", "hi", "#v1.a2s"] {
            assert!(State::decode(h).is_none())
        }
    }
    #[test]
    fn round_trip() {
        let mut s = State::default();
        s.snapshot = Some(s.items.clone());
        s.items.pop();
        s.rotate(2);
        assert_eq!(State::decode(&s.hash()), Some(s))
    }
    #[test]
    fn untrusted_geometry() {
        let mut s = State::default();
        s.items[1].pos = s.items[0].pos;
        assert!(State::decode(&s.hash()).is_none());
        s.items[0].rot = usize::MAX;
        assert!(State::decode(&s.hash()).is_none())
    }
    #[test]
    fn movement_and_rotation() {
        let mut s = State::default();
        assert!(!s.place(0, [u32::MAX; 3]));
        assert!(!s.place(1, [0; 3]));
        s.items.truncate(1);
        assert!(s.place(0, [10; 3]));
        assert!(s.rotate(0));
        assert_eq!(s.items[0].size(), [220, 280, 150]);
    }
    #[test]
    fn battery_priority() {
        let mut s = State::default();
        s.items[4].mah = 28000;
        assert_eq!(s.verdict(), Verdict::Battery)
    }
    #[test]
    fn personal_item() {
        let mut s = State::default();
        s.set_bag(3);
        s.set_rule(3);
        assert_eq!(s.verdict(), Verdict::Unpacked);
        s.items.clear();
        assert_eq!(s.verdict(), Verdict::Ok)
    }

    #[test]
    fn stacked_boxes_touch_without_intersecting() {
        let mut s = State {
            body: [100, 100, 200],
            items: vec![Item::new(7); 3],
            ..State::default()
        };
        s.pack();
        assert_eq!(s.items[0].pos, Some([0; 3]));
        assert_eq!(s.items[1].pos, Some([0, 0, 100]));
        assert_eq!(s.items[2].pos, None);
        assert_eq!(s.used(), volume(s.inside()));
        assert_eq!(s.weight(), s.tare + 600);
        assert_eq!(s.verdict(), Verdict::Unpacked);
    }

    #[test]
    fn packing_requires_axis_permutation() {
        let mut s = State {
            body: [150, 280, 220],
            items: vec![Item::new(0)],
            ..State::default()
        };
        s.pack();
        assert_eq!(s.items[0].size(), s.inside());
        assert_eq!(s.items[0].pos, Some([0; 3]));
        let once = s.clone();
        s.pack();
        assert_eq!(s, once);
    }

    #[test]
    fn third_power_bank_warns_even_below_100_wh() {
        let mut s = State {
            items: vec![Item::new(POWER); 3],
            ..State::default()
        };
        s.pack();
        assert_eq!(s.verdict(), Verdict::Battery);
        s.items.pop();
        assert_eq!(s.verdict(), Verdict::Ok);
    }

    #[test]
    fn bounded_share_payload() {
        let mut s = State {
            items: vec![Item::new(7); MAX_ITEMS],
            ..State::default()
        };
        s.pack();
        s.snapshot = Some(s.items.clone());
        assert_eq!(State::decode(&s.hash()), Some(s.clone()));
        s.items.push(Item::new(0));
        assert!(State::decode(&s.hash()).is_none());
        assert!(State::decode(&"x".repeat(20001)).is_none());
    }
}
