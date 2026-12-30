//! Renders what a list asks for with the app's own engine: any instrument or sound file through any effects.
//! `klang7 -- dump` prints every module with its knobs; `klang7 -- kits <folder>` writes the drums as mono f32 at 44.1 kHz; `klang7 -- <folder> <list>` reads lines of
//! `name | module{Knob=0.5,Menu=Item}@file.wav | effect{...} | keys=45 0 47,step=4992,gate=0.8,tail=0`,
//! (`lfo=Knob:rate:depth` swings a knob of the last module in a sine), the file for the Sampler alone, and writes stereo f32 at 48 kHz.
use honeydew::audio_engine::SongAudioEngine;
use honeydew::params::{ModuleSpec, module_spec};
use honeydew::sample_cache::SampleCache;
use honeydew::song::mods::{self, ModKind, ModSource, ModTarget};
use honeydew::song::{AutomationTarget, ChannelKind, Song};
use honeydew_audio::device::AudioRenderer;

fn all() -> impl Iterator<Item = &'static ModuleSpec> {
    (0..=u16::MAX).filter_map(module_spec)
}

fn render(folder: &str, line: &str) -> Option<()> {
    let mut parts = line.split('|').map(str::trim).collect::<Vec<_>>();
    let name = parts.remove(0);
    let how = parts.pop()?;
    let mut song = Song {
        tempo_bpm: 144.0,
        ..Song::default()
    };
    song.add_channel(ChannelKind::Rack);
    let mut file = None;
    let mut on = None;
    for part in parts {
        let (id, rest) = part.split_once('{')?;
        let (sets, at) = rest.split_once('}')?;
        let spec = all()
            .find(|m| m.display_name.eq_ignore_ascii_case(id) || m.id.to_string() == id)
            .unwrap_or_else(|| panic!("no module {id}"));
        let rack = &mut song.channels[1].rack;
        let k = rack.add(spec.id);
        on = Some((k, spec));
        let module = rack.get_mut(k)?;
        for set in sets.split(',').filter(|s| !s.is_empty()) {
            let (knob, v) = set.split_once('=')?;
            let p = (0..spec.params.len())
                .find(|&p| spec.params[p].name.eq_ignore_ascii_case(knob) || p.to_string() == knob)
                .unwrap_or_else(|| panic!("no knob {knob} in {id}"));
            let items = spec.params[p].kind.items();
            module.params[p] = match items.iter().position(|i| i.eq_ignore_ascii_case(v)) {
                Some(i) => i as f32 / (items.len() - 1) as f32,
                None => v
                    .parse()
                    .unwrap_or_else(|_| panic!("{knob}={v}: {items:?}")),
            };
        }
        if let Some(wav) = at.strip_prefix('@') {
            let path = b"@L@\0tone.wav";
            let mut cstm = b"PATH".to_vec();
            cstm.extend((4 + path.len() as u32).to_le_bytes());
            cstm.extend((path.len() as u32).to_le_bytes());
            cstm.extend(path);
            module.file.custom_data = Some(cstm);
            file = Some(std::fs::read(format!("{folder}/{wav}")).unwrap());
        }
    }
    let mut keys: Vec<Vec<u8>> = Vec::new();
    let (mut step, mut gate, mut tail) = (4992, 0.8, 0);
    for set in how.split(',') {
        let (k, v) = set.split_once('=')?;
        match k.trim() {
            "keys" => {
                keys = v
                    .split_whitespace()
                    .map(|c| c.split('+').map(|k| k.parse().unwrap()).collect())
                    .collect()
            }
            "step" => step = v.parse().ok()?,
            "gate" => gate = v.parse().ok()?,
            "tail" => tail = v.parse().ok()?,
            _ => {
                let (instance_id, spec) = on?;
                let mut v = v.split(':');
                let (knob, rate, depth) = (v.next()?, v.next()?, v.next()?);
                let param = spec.params.iter().position(|p| p.name == knob)? as i32;
                let mut m = ModSource::new(ModKind::Lfo, &[]);
                m.params[mods::RATE] = mods::knob_at(rate.parse().ok()?, mods::RATES.len());
                m.picks[mods::STARTS] = 1;
                let target = AutomationTarget { instance_id, param };
                let depth = depth.parse().ok()?;
                let channel = song.channels[1].id;
                m.targets.push(ModTarget {
                    channel,
                    target,
                    depth,
                });
                song.channels[1].file.mods.push(m);
            }
        }
    }
    let mut cache = SampleCache::default();
    cache.load(&song, &|_| file.clone());
    let mut e = SongAudioEngine::with_samples(&song, 48_000.0, &cache).unwrap();
    let mut out = vec![0.0; 128 * 2];
    let mut all = Vec::new();
    (0..40).for_each(|_| e.render(&mut out, 2));
    keys.push(vec![0]);
    let last = keys.len() - 1;
    for (i, chord) in keys.iter().enumerate() {
        let on = || chord.iter().filter(|&&k| k > 0);
        on().for_each(|&k| e.note_on(1, k, 1.0));
        let long = if i == last { tail } else { step };
        let mut down = true;
        for n in (0..long).step_by(128) {
            if down && n as f32 >= gate * step as f32 {
                on().for_each(|&k| e.note_off(1, k));
                down = false;
            }
            e.render(&mut out, 2);
            all.extend(out.iter().flat_map(|v| v.to_le_bytes()));
        }
    }
    std::fs::write(format!("{folder}/{name}.st"), all).ok()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args[0] == "dump" {
        for m in all() {
            println!("{} {:?} {}", m.id, m.role, m.display_name);
            for (k, p) in m.params.iter().enumerate() {
                let t = [0.0, 0.25, 0.5, 0.75, 1.0]
                    .map(|v| p.kind.text_in(v, Default::default()))
                    .join(", ");
                println!(
                    "   {k} {} = {:.3} {} ({t})",
                    p.name,
                    p.default,
                    p.kind.items().join("/")
                );
            }
        }
        return;
    }
    if args[0] == "kits" {
        for (kit, pads) in honeydew_audio::builtin_drums::KITS {
            for pad in pads {
                let x = honeydew_audio::builtin_drums::builtin(&format!("Built-in/{kit}/{pad}"))
                    .unwrap();
                let b: Vec<u8> = x.left.iter().flat_map(|v| v.to_le_bytes()).collect();
                std::fs::write(format!("{}/{kit}_{pad}.f32", args[1]).replace(' ', "_"), b)
                    .unwrap();
            }
        }
        return;
    }
    let list = std::fs::read_to_string(&args[1]).unwrap();
    for line in list
        .lines()
        .filter(|l| l.contains('|') && !l.starts_with('#'))
    {
        render(&args[0], line).unwrap_or_else(|| panic!("{line}"));
    }
}
