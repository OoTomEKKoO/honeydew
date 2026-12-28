//! ROUNDS in the app ([`crate::ui::rounds`]): every live key played while the song runs and REC is off is written down for
//! the current track's clip, a list for each pass of its loop. A chosen one plays with the clip, in the engine's song
//! alone ([`HoneydewApp::with_round`]), until it is kept or let go. Nothing of it is saved with the song.

use eframe::egui;

use super::HoneydewApp;
use super::note_record::Now;
use crate::audio_link::Handover;
use crate::song::{Clip, Event, LaneKind, PPQ, Song};
use crate::ui::rounds::{self, Ask, Round, Shelf, WELLS};
use crate::ui::views::SongEdit;

/// A clip by its channel's id, its lane and its own id.
type Key = (i32, usize, u32);

/// How many clips' rounds are remembered.
const CLIPS: usize = 8;

#[derive(Default)]
struct Pile {
    rounds: Vec<Round>,
    count: u32,
}

#[derive(Default)]
pub(super) struct Rounds {
    /// The clips played over, the last one last.
    piles: Vec<(Key, Pile)>,
    /// The round heard with its clip.
    pick: Option<(Key, u32)>,
    /// The clip and the pass the playhead was in, and where in it.
    pass: Option<(Key, u64, f64)>,
    /// The keys down: the key and its event's index in the round under way.
    open: Vec<(u8, usize)>,
}

impl Rounds {
    fn pile(&mut self, key: Key) -> &mut Pile {
        if let Some(k) = self.piles.iter().position(|p| p.0 == key) {
            return &mut self.piles[k].1;
        }
        if self.piles.len() == CLIPS {
            self.piles.remove(0);
        }
        self.piles.push((key, Pile::default()));
        &mut self.piles.last_mut().expect("just pushed").1
    }

    /// The round under way ends: its open notes at tick `at` of the loop.
    fn close(&mut self, at: f64) {
        let Some((key, ..)) = self.pass.take() else {
            return;
        };
        let open = std::mem::take(&mut self.open);
        let pile = self.pile(key);
        let Some(round) = pile.rounds.last_mut().filter(|r| r.now) else {
            return;
        };
        for (_, i) in open {
            end(&mut round.events[i], at);
        }
        round.now = false;
        let more = pile.rounds.len().saturating_sub(WELLS);
        pile.rounds.drain(..more);
    }

    fn chosen(&self, key: Key) -> Option<u32> {
        self.pick.filter(|p| p.0 == key).map(|p| p.1)
    }
}

/// Ends the note `e` at tick `at`.
fn end(e: &mut Event, at: f64) {
    if let Event::Note { pos, len_beats, .. } = e {
        *len_beats = ((at - f64::from(*pos)) / f64::from(PPQ)).max(0.03);
    }
}

fn find(song: &Song, key: Key) -> Option<(usize, &Clip)> {
    let channel = song.channels.iter().position(|c| c.id == key.0)?;
    let lane = song.channels[channel].lanes.get(key.1)?;
    Some((channel, lane.clips.iter().find(|c| c.id == key.2)?))
}

fn find_mut(song: &mut Song, key: Key) -> Option<&mut Clip> {
    let channel = song.channels.iter_mut().find(|c| c.id == key.0)?;
    let lane = channel.lanes.get_mut(key.1)?;
    lane.clips.iter_mut().find(|c| c.id == key.2)
}

/// `events` go into `clip`: beside its notes, or in their place.
fn write(clip: &mut Clip, events: &[Event], over: bool) {
    if !over {
        clip.events
            .retain(|e| !matches!(e, Event::Note { .. } | Event::Drum { .. }));
    }
    clip.events.extend_from_slice(events);
    clip.events.sort_by_key(Event::pos);
}

impl HoneydewApp {
    /// The clip rounds are played over: the current track's current one, if it holds notes or hits.
    fn round_clip(&mut self) -> Option<Key> {
        let show = self.settings.show_hidden_tracks;
        let clips = &mut self.main_screen.clips;
        let r = clips.clip_for(&self.song, self.selected_channel, show)?;
        let channel = self.song.channels.get(r.channel)?;
        let kind = channel.lanes.get(r.lane)?.kind;
        let plays = channel.kind.plays_notes() && matches!(kind, LaneKind::Notes | LaneKind::Drums);
        plays.then_some((channel.id, r.lane, r.id))
    }

    /// Each frame before REC takes the frame's keys: the passes go on, and the page's asks are done.
    pub(super) fn rounds(&mut self, ctx: &egui::Context, now: &Now) {
        let key = self.round_clip();
        // The song without its clip: what is chosen goes.
        if (self.rounds.pick).is_some_and(|p| find(&self.song, p.0).is_none()) {
            self.rounds.pick = None;
        }
        let place = key.and_then(|key| {
            let clip = find(&self.song, key)?.1;
            let long = clip.loop_ticks()?;
            let at = now.tick as f64 - f64::from(clip.start_tick);
            let pass = (at / long).floor();
            Some((key, pass as i64 as u64, at - pass * long, long))
        });
        let runs = now.playing && !now.armed && !now.counting_in;
        if let Some((was, pass, at)) = self.rounds.pass {
            match place.filter(|_| runs) {
                Some((k, p, now_at, _)) if (k, p) == (was, pass) && now_at >= at => {}
                // Over the end of the loop the held notes last to it; elsewhere to where they were.
                Some((k, .., now_at, long)) if k == was && !now.jumped && now_at < at => {
                    self.rounds.close(long);
                }
                _ => self.rounds.close(at),
            }
        }
        let place = place.filter(|_| runs);
        self.rounds.pass = place.map(|p| (p.0, p.1, p.2));
        if let Some((key, _, at, _)) = place {
            self.round_keys(key, at, now.channel);
        }
        if let Some(ask) = rounds::asked(ctx) {
            self.round_ask(key, ask, now.tick);
        }
        let Some(key) = key else {
            return rounds::put(ctx, Shelf::default());
        };
        let long = find(&self.song, key).and_then(|c| c.1.loop_ticks());
        let mut shown = self.rounds.pile(key).rounds.clone();
        shown.drain(..shown.len().saturating_sub(WELLS));
        rounds::put(
            ctx,
            Shelf {
                rounds: shown,
                pick: self.rounds.chosen(key),
                long: long.unwrap_or(0.0),
                at: place.map(|p| p.2),
            },
        );
    }

    /// The frame's live keys of `channel` go into the round under way, at tick `at` of its clip.
    fn round_keys(&mut self, key: Key, at: f64, channel: usize) {
        let keys: Vec<_> = (self.note_record.keys.iter())
            .filter(|k| k.0 == channel)
            .copied()
            .collect();
        let kit = (self.song.channels.get(channel)).and_then(|c| c.drum_kit.as_ref());
        for (_, k, velocity) in keys {
            let mut open = std::mem::take(&mut self.rounds.open);
            let pile = self.rounds.pile(key);
            let under_way = pile.rounds.last_mut().filter(|r| r.now);
            if let Some(round) = under_way {
                for (_, i) in open.iter().filter(|o| o.0 == k) {
                    end(&mut round.events[*i], at);
                }
            }
            open.retain(|o| o.0 != k);
            if let Some(v) = velocity {
                if !pile.rounds.last().is_some_and(|r| r.now) {
                    pile.count += 1;
                    pile.rounds.push(Round {
                        n: pile.count,
                        events: Vec::new(),
                        now: true,
                    });
                }
                let round = pile.rounds.last_mut().expect("under way");
                let velocity = (v * 255.0).round().clamp(1.0, 255.0) as u8;
                let pos = at as u32;
                match kit {
                    Some(kit) => {
                        let hit = |slot: &usize| kit.pad_note(*slot) == Some(k);
                        for pad in (0..kit.slots.len()).filter(hit) {
                            round.events.push(Event::Drum {
                                chance: Event::ALWAYS,
                                pos,
                                len_beats: 0.0,
                                pad: pad as u8,
                                velocity,
                                pan: Event::DEFAULT_PAN,
                                value: Event::DEFAULT_PITCH,
                                repeat: 0,
                            });
                        }
                    }
                    None => {
                        open.push((k, round.events.len()));
                        round.events.push(Event::Note {
                            pos,
                            len_beats: 0.0,
                            key: k,
                            velocity,
                            pan: Event::DEFAULT_PAN,
                            slide: false,
                        });
                    }
                }
            }
            self.rounds.open = open;
        }
    }

    fn round_ask(&mut self, key: Option<Key>, ask: Ask, tick: u64) {
        let Some(key) = key else {
            return;
        };
        let was = self.rounds.pick;
        let chosen = self.rounds.chosen(key);
        let last = |p: &Pile| p.rounds.iter().rev().find(|r| !r.now).map(|r| r.n);
        match ask {
            Ask::Hear(n) => {
                self.rounds.pick = (chosen != Some(n)).then_some((key, n));
                // Standing still there is nothing to hear.
                if self.rounds.pick.is_some() && !self.main_screen.playing {
                    // As the step grid's play key: at the next frame's transport.
                    self.slots.drum_editor.step.play = true;
                }
            }
            Ask::LetGo => {
                self.rounds.pick = None;
                // The chosen one, or all of them.
                (self.rounds.pile(key).rounds)
                    .retain(|r| r.now || chosen.is_some_and(|n| r.n != n));
            }
            Ask::Keep | Ask::OnTop => {
                let pile = self.rounds.pile(key);
                let n = chosen.or_else(|| last(pile));
                let round = pile.rounds.iter().find(|r| Some(r.n) == n);
                let events = round.map_or(Vec::new(), |r| r.events.clone());
                let beats = self.song.time_sig.bar_beats();
                let clip = find_mut(&mut self.song, key);
                if let Some(clip) = clip.filter(|_| !events.is_empty()) {
                    write(clip, &events, ask == Ask::OnTop);
                    clip.fit_loop(beats);
                    self.rounds.pick = None;
                    return self.song_edited(SongEdit::Final, tick);
                }
            }
        }
        if self.rounds.pick != was {
            self.rebuild_as(tick, Handover::Edit);
        }
    }

    /// `song` as the engine plays it while a round is heard: with its notes in the clip. `None`: none is.
    pub(super) fn with_round(&self, song: &Song) -> Option<Song> {
        let (key, n) = self.rounds.pick?;
        let pile = self.rounds.piles.iter().find(|p| p.0 == key)?;
        let round = pile.1.rounds.iter().find(|r| r.n == n)?;
        find(song, key)?;
        let mut song = song.clone();
        write(find_mut(&mut song, key)?, &round.events, true);
        Some(song)
    }
}
