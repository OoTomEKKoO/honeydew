//! The Sampler's zones in its `CSTM`: where its own sound plays (`HDZ0`), and the sounds beside it, each with its path and
//! where it plays (`HDZn`, one after the other). A module without them has its one sound on every key, as before there
//! were any. The root of the own sound is a param of the module.

use honeydew_audio::sampler::{MAX_ZONES, SAMPLER, Zone};

use crate::flm::chunk::{ChunkIter, ChunkWriter, ContentPath, Cursor};
use crate::song::ModuleInstance;

const OWN: [u8; 4] = *b"HDZ0";
/// A sound beside the module's own; its path stands first in it, as in a `PATH`.
pub(crate) const MORE: [u8; 4] = *b"HDZn";
const VERSION: u8 = 1;
/// The bytes of a zone: the version, seven keys and numbers, five floats.
const LEN: usize = 1 + 7 + 5 * 4;

/// The names of [`Zones::lay`]'s ways.
pub(crate) const WAYS: [&str; 4] = ["SPLIT", "BY HIT", "IN TURN", "LAYERS"];

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Zones {
    /// Where the module's own sound plays; its `root` is the param's.
    pub own: Zone,
    pub more: Vec<(ContentPath, Zone)>,
}

fn bytes(z: &Zone) -> Vec<u8> {
    let [low, high] = z.keys;
    let [soft, hard] = z.hits;
    let mut out = vec![VERSION, low, high, z.fade, soft, hard, z.root, z.turn];
    for v in [z.tune, z.gain, z.pan, z.filter, z.start] {
        out.extend(v.to_le_bytes());
    }
    out
}

/// A zone from its bytes, everything in it within bounds; the default for one that is too short or of another version.
fn zone(b: &[u8]) -> Zone {
    if b.len() < LEN || b[0] != VERSION {
        return Zone::default();
    }
    let key = |i: usize| b[i].min(127);
    let float = |i: usize, low: f32, high: f32, or: f32| {
        let at = 8 + 4 * i;
        let v = f32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]]);
        if v.is_finite() {
            v.clamp(low, high)
        } else {
            or
        }
    };
    Zone {
        keys: [key(1).min(key(2)), key(1).max(key(2))],
        fade: key(3),
        hits: [key(4).min(key(5)), key(4).max(key(5))],
        root: key(6),
        turn: key(7),
        tune: float(0, -48.0, 48.0, 0.0),
        gain: float(1, 0.0, 4.0, 1.0),
        pan: float(2, -1.0, 1.0, 0.0),
        filter: float(3, -1.0, 1.0, 0.0),
        start: float(4, 0.0, 1.0, 0.0),
    }
}

impl Zones {
    pub fn read(blob: &[u8]) -> Self {
        let mut out = Self::default();
        for chunk in ChunkIter::new(blob, "CSTM").map_while(Result::ok) {
            if chunk.id == OWN {
                out.own = zone(chunk.payload);
            } else if chunk.id == MORE && out.more.len() + 1 < MAX_ZONES {
                let mut reader = Cursor::new(chunk.payload, "HDZn");
                let Ok(path) = reader.content_path32() else {
                    continue;
                };
                let long = chunk.payload.first_chunk().map(|b| u32::from_le_bytes(*b));
                let from = 4 + long.unwrap_or(0) as usize;
                let rest = chunk.payload.get(from..).unwrap_or_default();
                out.more.push((path, zone(rest)));
            }
        }
        out
    }

    /// `blob` with these zones in place of its own; every other chunk stays.
    pub fn write_into(&self, blob: &[u8]) -> Vec<u8> {
        let mut w = ChunkWriter::default();
        for chunk in ChunkIter::new(blob, "CSTM").map_while(Result::ok) {
            if chunk.id != OWN && chunk.id != MORE {
                // What was read as a chunk is one.
                let _ = w.chunk(chunk.id, |w| w.raw(chunk.payload));
            }
        }
        if self.own != Zone::default() {
            let _ = w.chunk(OWN, |w| w.raw(&bytes(&self.own)));
        }
        for (path, zone) in &self.more {
            let _ = w.chunk(MORE, |w| {
                w.content_path32(path)?;
                w.raw(&bytes(zone))
            });
        }
        w.into_bytes()
    }

    pub fn count(&self) -> usize {
        1 + self.more.len()
    }

    pub fn get(&self, k: usize) -> Option<&Zone> {
        match k {
            0 => Some(&self.own),
            k => self.more.get(k - 1).map(|(_, z)| z),
        }
    }

    pub fn get_mut(&mut self, k: usize) -> Option<&mut Zone> {
        match k {
            0 => Some(&mut self.own),
            k => self.more.get_mut(k - 1).map(|(_, z)| z),
        }
    }

    /// Where zone `k` of `n` plays when they are laid out the way `way` ([`WAYS`]); the rest of it stays.
    fn laid(z: &Zone, way: usize, k: usize, n: usize) -> Zone {
        let mut z = Zone {
            keys: [0, 127],
            fade: 0,
            hits: [0, 127],
            root: 60,
            turn: 0,
            ..*z
        };
        match way {
            // Five octaves shared out, the first and the last to the ends of the keyboard.
            0 if n > 1 => {
                let at = |k: usize| (36 + 60 * k / n) as u8;
                let (low, high) = (at(k), at(k + 1).max(at(k) + 1) - 1);
                let mid = (low + high) / 2;
                let c = (mid + 6) / 12 * 12;
                z.root = if (low..=high).contains(&c) { c } else { mid };
                z.keys = [
                    if k == 0 { 0 } else { low },
                    if k + 1 == n { 127 } else { high },
                ];
            }
            1 => {
                let at = |k: usize| (128 * k / n) as u8;
                z.hits = [at(k), at(k + 1) - 1];
            }
            2 if n > 1 => z.turn = (k + 1) as u8,
            _ => {}
        }
        z
    }

    /// Lays all of them out the way `way`.
    pub fn lay(&mut self, way: usize) {
        let n = self.count();
        for k in 0..n {
            if let Some(z) = self.get_mut(k) {
                *z = Self::laid(z, way, k, n);
            }
        }
    }

    /// The way they are laid out, if it is one of [`WAYS`].
    pub fn way(&self) -> Option<usize> {
        let n = self.count();
        (0..WAYS.len()).find(|&way| {
            (0..n).all(|k| (self.get(k)).is_some_and(|z| *z == Self::laid(z, way, k, n)))
        })
    }

    /// Puts a sound in place `k`, or a new one after the others; those stay laid out as they were.
    pub fn put(&mut self, k: usize, path: ContentPath) {
        if let Some((own, _)) = k.checked_sub(1).and_then(|k| self.more.get_mut(k)) {
            *own = path;
        } else if self.count() < MAX_ZONES {
            let way = self.way();
            self.more.push((path, Zone::default()));
            if let Some(way) = way {
                self.lay(way);
            }
        }
    }
}

/// `module`'s zones; the root of its own sound from its param.
pub(crate) fn zones(module: &ModuleInstance) -> Zones {
    let blob = module.file.custom_data.as_deref();
    let blob = blob.filter(|_| module.type_id == SAMPLER);
    let mut zones = blob.map(Zones::read).unwrap_or_default();
    let root = module.params.get(honeydew_audio::sampler::ROOT);
    zones.own.root = root.map_or(60, |v| (v * 127.0).round().clamp(0.0, 127.0) as u8);
    zones
}

/// Gives `module` its zones back. Whether that turned its root.
pub(crate) fn store(module: &mut ModuleInstance, zones: &Zones) -> bool {
    let mut zones = zones.clone();
    let root = f32::from(zones.own.root) / 127.0;
    zones.own.root = Zone::default().root;
    let blob = module.file.custom_data.as_deref().unwrap_or_default();
    module.file.custom_data = Some(zones.write_into(blob));
    let param = &mut module.params[honeydew_audio::sampler::ROOT];
    let turned = (*param - root).abs() > 1e-4;
    if turned {
        *param = root;
    }
    turned
}

/// The sound of zone `k`.
pub(crate) fn sound(module: &ModuleInstance, k: usize) -> Option<ContentPath> {
    match k {
        0 => super::slicer::loop_path(module),
        k => zones(module).more.get(k - 1).map(|(path, _)| path.clone()),
    }
}

/// Every sound `module` plays: a Slicer's loop, or a Sampler's own and those beside it.
pub(crate) fn sounds(module: &ModuleInstance) -> Vec<ContentPath> {
    let own = super::slicer::loop_path(module);
    let more = zones(module).more.into_iter().map(|(path, _)| path);
    own.into_iter().chain(more).collect()
}

/// Takes zone `k` away. Of the module's own sound the next one takes the place; the last one stays.
pub(crate) fn remove(module: &mut ModuleInstance, k: usize) -> bool {
    let mut zones = zones(module);
    if zones.more.is_empty() || k >= zones.count() {
        return false;
    }
    let way = zones.way();
    let (path, zone) = zones.more.remove(k.saturating_sub(1));
    if k == 0 {
        zones.own = zone;
        // The slices were the old sound's.
        let blob = module.file.custom_data.as_deref().unwrap_or_default();
        let blob = super::slicer_data::SliceData::default().write_into(blob);
        let mut w = ChunkWriter::default();
        let _ = w.chunk(*b"PATH", |w| w.content_path32(&path));
        for chunk in ChunkIter::new(&blob, "CSTM").map_while(Result::ok) {
            if chunk.id != *b"PATH" {
                let _ = w.chunk(chunk.id, |w| w.raw(chunk.payload));
            }
        }
        module.file.custom_data = Some(w.into_bytes());
    }
    if let Some(way) = way {
        zones.lay(way);
    }
    store(module, &zones);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(name: &str) -> ContentPath {
        ContentPath::Plain(format!("/sounds/{name}.wav"))
    }

    fn sampler() -> ModuleInstance {
        let mut module = ModuleInstance::new(SAMPLER, 3);
        let mut w = ChunkWriter::default();
        w.chunk(*b"PATH", |w| w.content_path32(&path("one")))
            .unwrap();
        w.chunk(*b"SENS", |w| w.raw(&[0, 0, 128, 62, 1])).unwrap();
        module.file.custom_data = Some(w.into_bytes());
        module
    }

    #[test]
    fn zones_come_back_as_they_were() {
        let mut module = sampler();
        let before = module.file.custom_data.clone();
        assert_eq!(zones(&module).count(), 1);
        let mut set = zones(&module);
        set.own.keys = [10, 59];
        set.own.root = 48;
        set.put(1, path("two"));
        set.put(2, path("three"));
        let z = set.get_mut(2).unwrap();
        (z.hits, z.tune, z.gain, z.filter) = ([64, 127], -3.5, 0.7, -0.4);
        assert!(store(&mut module, &set));
        assert_eq!(zones(&module), set);
        assert_eq!(sounds(&module), [path("one"), path("two"), path("three")]);
        // Without them the module is as it was.
        store(&mut module, &Zones::default());
        assert_eq!(module.file.custom_data, before);
    }

    #[test]
    fn a_damaged_zone_is_a_new_one() {
        assert_eq!(zone(&[1, 2, 3]), Zone::default());
        let mut b = bytes(&Zone::default());
        b[1] = 255;
        b[8..12].copy_from_slice(&f32::NAN.to_le_bytes());
        let z = zone(&b);
        assert_eq!((z.keys, z.tune), ([127, 127], 0.0));
        for cut in 0..30 {
            let blob = [&b"HDZn"[..], &[cut, 0, 0, 0], &vec![200; cut as usize]].concat();
            Zones::read(&blob);
        }
    }

    /// Each way of laying them out leaves no key and no hit without a sound, and a new one joins in.
    #[test]
    fn every_key_and_hit_has_its_sound() {
        for way in 0..WAYS.len() {
            let mut set = Zones::default();
            for n in 1..=9 {
                set.lay(way);
                for key in 0..128 {
                    for hit in 0..128 {
                        let plays = (0..n).filter(|&k| set.get(k).unwrap().weight(key, hit) > 0.0);
                        let want = if way < 2 { 1 } else { n };
                        assert_eq!(plays.count(), want, "{way} {n}: {key} {hit}");
                    }
                }
                if n > 1 {
                    assert_eq!(set.way(), Some(way));
                }
                set.put(n, path("more"));
                assert_eq!(set.count(), n + 1);
            }
        }
    }

    #[test]
    fn the_next_sound_takes_the_place_of_the_first() {
        let mut module = sampler();
        let mut set = zones(&module);
        set.put(1, path("two"));
        set.put(2, path("three"));
        store(&mut module, &set);
        assert!(remove(&mut module, 0));
        assert_eq!(sounds(&module), [path("two"), path("three")]);
        assert!(remove(&mut module, 1));
        assert_eq!(sounds(&module), [path("two")]);
        assert_eq!(zones(&module).own, Zone::default());
        assert!(!remove(&mut module, 0));
    }
}
